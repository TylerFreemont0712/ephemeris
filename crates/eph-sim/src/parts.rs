//! Part definitions, loaded from `data/parts.toml`.

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    Command,
    Tank,
    Engine,
    Decoupler,
    Parachute,
    Fins,
    NoseCone,
    Structural,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PartDef {
    pub id: String,
    pub name: String,
    pub kind: PartKind,
    /// Stack length along the vessel axis (m). Radial parts use 0.
    #[serde(default)]
    pub length: f64,
    #[serde(default)]
    pub radius_top: f64,
    #[serde(default)]
    pub radius_bottom: f64,
    /// Mass without propellant or ablator (kg).
    pub dry_mass: f64,
    #[serde(default)]
    pub color: Option<[f32; 3]>,
    #[serde(default)]
    pub aero: AeroDef,
    #[serde(default)]
    pub thermal: ThermalDef,
    pub tank: Option<TankDef>,
    pub engine: Option<EngineDef>,
    pub parachute: Option<ChuteDef>,
    pub fins: Option<FinDef>,
    /// Torque available from reaction wheels / control moment gyros (N·m, each axis).
    #[serde(default)]
    pub reaction_torque: f64,
    /// Impact speed this part survives (m/s).
    #[serde(default = "default_crash")]
    pub crash_tolerance: f64,
}

fn default_crash() -> f64 {
    8.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct AeroDef {
    /// Axial drag coefficient when this part leads nose-first.
    pub nose_cd: f64,
    /// Axial drag coefficient when this part leads tail-first.
    pub tail_cd: f64,
    /// Effective nose radius for stagnation heating (m).
    pub nose_radius: f64,
    /// Viscous cross-flow drag coefficient of the part's side area.
    pub cross_cd: f64,
}

impl Default for AeroDef {
    fn default() -> Self {
        AeroDef {
            nose_cd: 0.8,
            tail_cd: 0.9,
            nose_radius: 0.5,
            cross_cd: 1.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ThermalDef {
    /// Temperature at which the part fails (K).
    pub max_temp: f64,
    /// Specific heat of the heated skin (J/kg/K).
    pub heat_capacity: f64,
    /// Mass of the skin that absorbs heat (kg); defaults to 10% of dry mass when 0.
    pub skin_mass: f64,
    pub emissivity: f64,
    /// Ablative heat-shield material (kg).
    pub ablator_mass: f64,
    /// Temperature at which the ablator starts to char away (K).
    pub ablation_temp: f64,
    /// Effective heat of ablation (J/kg).
    pub ablation_heat: f64,
}

impl Default for ThermalDef {
    fn default() -> Self {
        ThermalDef {
            max_temp: 1_200.0,
            heat_capacity: 900.0,
            skin_mass: 0.0,
            emissivity: 0.8,
            ablator_mass: 0.0,
            ablation_temp: 800.0,
            ablation_heat: 3.0e7,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct TankDef {
    /// Usable propellant (kg), mixed at the engine's ratio.
    pub propellant: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EngineDef {
    /// Vacuum thrust (N).
    pub thrust_vac: f64,
    pub isp_vac: f64,
    pub isp_sl: f64,
    /// Lowest throttle setting the engine can hold (0–1).
    #[serde(default)]
    pub min_throttle: f64,
    #[serde(default)]
    pub gimbal_deg: f64,
    /// Number of ignitions; negative = unlimited.
    #[serde(default = "default_ignitions")]
    pub ignitions: i32,
    /// Cluster engines can gimbal differentially for roll control.
    #[serde(default)]
    pub roll_control: bool,
}

fn default_ignitions() -> i32 {
    -1
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChuteDef {
    /// Canopy reference area (m²).
    pub area: f64,
    #[serde(default = "default_chute_cd")]
    pub cd: f64,
    /// Above this airspeed the chute waits (armed) instead of opening (m/s).
    #[serde(default = "default_chute_speed")]
    pub max_deploy_speed: f64,
}

fn default_chute_cd() -> f64 {
    1.5
}
fn default_chute_speed() -> f64 {
    250.0
}

#[derive(Clone, Debug, Deserialize)]
pub struct FinDef {
    /// Total planform area of the fin set (m²).
    pub area: f64,
    /// Normal-force slope per radian.
    #[serde(default = "default_cn_alpha")]
    pub cn_alpha: f64,
    /// Span outward from the parent's surface (m), for rendering and inertia.
    #[serde(default = "default_span")]
    pub span: f64,
    /// Root chord (m).
    #[serde(default = "default_chord")]
    pub chord: f64,
}

fn default_cn_alpha() -> f64 {
    3.0
}
fn default_span() -> f64 {
    1.0
}
fn default_chord() -> f64 {
    2.0
}

#[derive(Clone, Debug, Deserialize)]
pub struct PartsFile {
    pub part: Vec<PartDef>,
}
