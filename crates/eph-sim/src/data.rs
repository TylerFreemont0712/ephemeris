//! Loading the moddable data files: solar system, parts, crafts and scenarios (TOML).

use crate::atmosphere::Atmosphere;
use crate::math::AU;
use crate::orbit::Elements;
use crate::parts::{PartDef, PartsFile};
use crate::system::{Body, SolarSystem};
use crate::vessel::{PartInstance, Vessel};
use crate::weather::Weather;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
struct SystemFile {
    body: Vec<BodyDef>,
}

#[derive(Debug, Deserialize)]
struct BodyDef {
    name: String,
    parent: Option<String>,
    gm: f64,
    radius: f64,
    #[serde(default)]
    j2: f64,
    #[serde(default)]
    j2_radius: f64,
    #[serde(default)]
    rotation_period: f64,
    #[serde(default)]
    axial_tilt_deg: f64,
    #[serde(default)]
    rotation_at_epoch_deg: f64,
    orbit: Option<OrbitDef>,
    atmosphere: Option<Atmosphere>,
    #[serde(default = "default_style")]
    style: String,
    #[serde(default = "default_color")]
    color: [f32; 3],
}

fn default_style() -> String {
    "rocky".into()
}
fn default_color() -> [f32; 3] {
    [0.6, 0.6, 0.6]
}

#[derive(Debug, Deserialize)]
struct OrbitDef {
    #[serde(default)]
    a_m: f64,
    #[serde(default)]
    a_au: f64,
    e: f64,
    #[serde(default)]
    i_deg: f64,
    #[serde(default)]
    lan_deg: f64,
    #[serde(default)]
    argp_deg: f64,
    #[serde(default)]
    m0_deg: f64,
    #[serde(default)]
    epoch: f64,
}

pub fn load_system(text: &str) -> Result<SolarSystem, String> {
    let file: SystemFile = toml::from_str(text).map_err(|e| format!("system: {e}"))?;
    let names: Vec<String> = file.body.iter().map(|b| b.name.clone()).collect();
    let mut bodies = Vec::new();
    for b in file.body {
        let parent = match &b.parent {
            Some(p) => Some(
                names
                    .iter()
                    .position(|n| n == p)
                    .ok_or_else(|| format!("body {}: unknown parent {p}", b.name))?,
            ),
            None => None,
        };
        let elements = b.orbit.map(|o| Elements {
            a: if o.a_m > 0.0 { o.a_m } else { o.a_au * AU },
            e: o.e,
            i: o.i_deg.to_radians(),
            lan: o.lan_deg.to_radians(),
            argp: o.argp_deg.to_radians(),
            m0: o.m0_deg.to_radians(),
            epoch: o.epoch,
        });
        bodies.push(Body {
            j2_radius: if b.j2_radius > 0.0 {
                b.j2_radius
            } else {
                b.radius
            },
            name: b.name,
            parent,
            gm: b.gm,
            radius: b.radius,
            j2: b.j2,
            rotation_period: b.rotation_period,
            axial_tilt: b.axial_tilt_deg.to_radians(),
            rotation_at_epoch: b.rotation_at_epoch_deg.to_radians(),
            elements,
            atmosphere: b.atmosphere,
            soi: f64::INFINITY,
            style: b.style,
            color: b.color,
        });
    }
    for (i, b) in bodies.iter().enumerate() {
        // Parents must come first so absolute positions resolve in order.
        if let Some(p) = b.parent
            && p >= i
        {
            return Err(format!("body {} must be listed after its parent", b.name));
        }
    }
    let mut sys = SolarSystem { bodies };
    sys.compute_soi();
    Ok(sys)
}

pub type PartLibrary = HashMap<String, Arc<PartDef>>;

pub fn load_parts(text: &str) -> Result<PartLibrary, String> {
    let file: PartsFile = toml::from_str(text).map_err(|e| format!("parts: {e}"))?;
    Ok(file
        .part
        .into_iter()
        .map(|p| (p.id.clone(), Arc::new(p)))
        .collect())
}

#[derive(Debug, Deserialize)]
struct CraftFile {
    name: String,
    part: Vec<CraftPart>,
}

#[derive(Debug, Deserialize)]
struct CraftPart {
    id: String,
    #[serde(default = "no_stage")]
    stage: i32,
    #[serde(default)]
    radial: Vec<String>,
}

fn no_stage() -> i32 {
    -1
}

pub fn build_vessel(text: &str, lib: &PartLibrary) -> Result<Vessel, String> {
    let craft: CraftFile = toml::from_str(text).map_err(|e| format!("craft: {e}"))?;
    let get = |id: &str| {
        lib.get(id)
            .cloned()
            .ok_or_else(|| format!("craft {}: unknown part {id}", craft.name))
    };
    let mut parts = Vec::new();
    for cp in &craft.part {
        let def = get(&cp.id)?;
        let radial = cp
            .radial
            .iter()
            .map(|r| get(r))
            .collect::<Result<Vec<_>, _>>()?;
        parts.push(PartInstance::new(def, radial, cp.stage));
    }
    if parts.is_empty() {
        return Err(format!("craft {} has no parts", craft.name));
    }
    Ok(Vessel::new(craft.name, parts))
}

#[derive(Clone, Debug, Deserialize)]
pub struct ScenarioDef {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub craft: String,
    /// Seconds since J2000.
    #[serde(default)]
    pub time: f64,
    pub start: StartDef,
    #[serde(default)]
    pub weather: Weather,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StartDef {
    Pad {
        body: String,
        latitude_deg: f64,
        longitude_deg: f64,
        #[serde(default)]
        heading_deg: f64,
    },
    Orbit {
        body: String,
        altitude: f64,
        #[serde(default)]
        inclination_deg: f64,
    },
}

/// Load everything from a `data/` directory and build the named scenario.
pub fn load_scenario(data_dir: &Path, scenario: &str) -> Result<crate::Simulation, String> {
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let system = load_system(&read(&data_dir.join("system.toml"))?)?;
    let parts = load_parts(&read(&data_dir.join("parts.toml"))?)?;
    let sc_path = data_dir.join("scenarios").join(format!("{scenario}.toml"));
    let sc: ScenarioDef =
        toml::from_str(&read(&sc_path)?).map_err(|e| format!("{}: {e}", sc_path.display()))?;
    let vessel = build_vessel(&read(&data_dir.join("crafts").join(&sc.craft))?, &parts)?;
    crate::Simulation::new(system, vessel, &sc)
}

/// Names of the scenarios available in `data/scenarios`.
pub fn list_scenarios(data_dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(data_dir.join("scenarios"))
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let p = e.path();
                    if p.extension()? != "toml" {
                        return None;
                    }
                    Some(p.file_stem()?.to_string_lossy().into_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}
