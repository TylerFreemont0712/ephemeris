//! Vessels: a stack of part instances treated as one rigid body, plus staging and Δv.

use crate::math::*;
use crate::parts::{PartDef, PartKind};
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct PartInstance {
    pub def: Arc<PartDef>,
    /// Radially attached parts (fins) — they ride on this stack part.
    pub radial: Vec<Arc<PartDef>>,
    /// Stage in which this part activates; negative = never.
    pub stage: i32,
    /// Bottom of the part along the vessel axis (m, vessel frame; 0 = bottom of the stack).
    pub y0: f64,
    pub propellant: f64,
    pub ablator: f64,
    /// Skin temperature (K).
    pub temperature: f64,
    pub engine_active: bool,
    pub engine_burning: bool,
    pub ignitions_left: i32,
    pub chute_armed: bool,
    /// 0..1 canopy inflation.
    pub chute_open: f64,
}

impl PartInstance {
    pub fn new(def: Arc<PartDef>, radial: Vec<Arc<PartDef>>, stage: i32) -> Self {
        let propellant = def.tank.as_ref().map_or(0.0, |t| t.propellant);
        let ablator = def.thermal.ablator_mass;
        let ignitions_left = def.engine.as_ref().map_or(0, |e| e.ignitions);
        PartInstance {
            def,
            radial,
            stage,
            y0: 0.0,
            propellant,
            ablator,
            temperature: 288.0,
            engine_active: false,
            engine_burning: false,
            ignitions_left,
            chute_armed: false,
            chute_open: 0.0,
        }
    }

    pub fn mass(&self) -> f64 {
        self.def.dry_mass
            + self.propellant
            + self.ablator
            + self.radial.iter().map(|r| r.dry_mass).sum::<f64>()
    }

    pub fn center_y(&self) -> f64 {
        self.y0 + self.def.length / 2.0
    }

    pub fn top_y(&self) -> f64 {
        self.y0 + self.def.length
    }

    pub fn max_radius(&self) -> f64 {
        self.def.radius_top.max(self.def.radius_bottom)
    }

    pub fn mean_radius(&self) -> f64 {
        (self.def.radius_top + self.def.radius_bottom) / 2.0
    }

    pub fn skin_mass(&self) -> f64 {
        if self.def.thermal.skin_mass > 0.0 {
            self.def.thermal.skin_mass
        } else {
            0.1 * self.def.dry_mass
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MassProps {
    pub mass: f64,
    /// Centre of mass along the vessel axis.
    pub com_y: f64,
    /// Principal moments (Ixx, Iyy, Izz) about the CoM; Y is the roll axis.
    pub inertia: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    /// CoM position in the body-fixed frame of the reference body.
    pub pos_bf: DVec3,
    /// Attitude relative to the body-fixed frame.
    pub att_bf: DQuat,
}

#[derive(Clone, Debug)]
pub struct Vessel {
    pub name: String,
    /// Stack from top (index 0) to bottom.
    pub parts: Vec<PartInstance>,
    pub ref_body: usize,
    /// CoM position relative to the reference body (inertial axes).
    pub r: DVec3,
    pub v: DVec3,
    /// Body → inertial.
    pub attitude: DQuat,
    /// Angular velocity in the body frame (rad/s).
    pub omega: DVec3,
    pub landed: Option<Landed>,
    pub destroyed: Option<String>,
    /// Next stage to activate when the player stages.
    pub next_stage: i32,
    /// CoM used last tick, to keep the structure continuous while propellant drains.
    pub last_com_y: f64,
    /// CoM displacement along the axis caused by staging, applied by the simulation.
    pub pending_com_shift: f64,
}

#[derive(Clone, Debug, Default)]
pub struct StageDv {
    pub label: String,
    pub dv_vac: f64,
    pub dv_here: f64,
    pub twr_here: f64,
    pub burn_time: f64,
    pub propellant: f64,
    pub start_mass: f64,
}

impl Vessel {
    pub fn new(name: String, parts: Vec<PartInstance>) -> Self {
        let next_stage = parts.iter().map(|p| p.stage).max().unwrap_or(-1);
        let mut v = Vessel {
            name,
            parts,
            ref_body: 0,
            r: DVec3::ZERO,
            v: DVec3::ZERO,
            attitude: DQuat::IDENTITY,
            omega: DVec3::ZERO,
            landed: None,
            destroyed: None,
            next_stage,
            last_com_y: 0.0,
            pending_com_shift: 0.0,
        };
        v.layout();
        v.last_com_y = v.mass_props().com_y;
        v
    }

    /// Recompute part positions from the bottom of the stack.
    pub fn layout(&mut self) {
        let mut y = 0.0;
        for p in self.parts.iter_mut().rev() {
            p.y0 = y;
            y += p.def.length;
        }
    }

    pub fn height(&self) -> f64 {
        self.parts.iter().map(|p| p.def.length).sum()
    }

    pub fn mass_props(&self) -> MassProps {
        let mut mass = 0.0;
        let mut my = 0.0;
        for p in &self.parts {
            let m = p.mass();
            mass += m;
            my += m * p.center_y();
        }
        let com_y = if mass > 0.0 { my / mass } else { 0.0 };
        let mut it = 0.0;
        let mut ia = 0.0;
        for p in &self.parts {
            let r = p.mean_radius().max(0.05);
            let l = p.def.length;
            let m = p.def.dry_mass + p.propellant + p.ablator;
            let d = p.center_y() - com_y;
            ia += 0.5 * m * r * r;
            it += m * (3.0 * r * r + l * l) / 12.0 + m * d * d;
            for f in &p.radial {
                let rr = r + f.fins.as_ref().map_or(0.5, |fd| fd.span / 2.0);
                let fy = p.y0 + f.fins.as_ref().map_or(1.0, |fd| fd.chord / 2.0) - com_y;
                ia += f.dry_mass * rr * rr;
                it += f.dry_mass * (0.5 * rr * rr + fy * fy);
            }
        }
        MassProps {
            mass,
            com_y,
            inertia: DVec3::new(it, ia, it),
        }
    }

    /// Segment index per part: decouplers start a new segment (and travel with the lower one).
    pub fn segments(&self) -> Vec<usize> {
        let mut seg = 0;
        self.parts
            .iter()
            .map(|p| {
                if p.def.kind == PartKind::Decoupler {
                    seg += 1;
                }
                seg
            })
            .collect()
    }

    /// Activate the next stage. Returns human-readable events.
    pub fn stage(&mut self) -> Vec<String> {
        let mut events = Vec::new();
        if self.next_stage < 0 {
            events.push("No more stages".to_string());
            return events;
        }
        let s = self.next_stage;
        self.next_stage -= 1;
        let mut cut: Option<usize> = None;
        for (i, p) in self.parts.iter_mut().enumerate() {
            if p.stage != s {
                continue;
            }
            match p.def.kind {
                PartKind::Engine => {
                    p.engine_active = true;
                    events.push(format!("Stage {s}: {} armed", p.def.name));
                }
                PartKind::Decoupler => {
                    cut = Some(cut.map_or(i, |c| c.min(i)));
                }
                PartKind::Parachute => {
                    p.chute_armed = true;
                    events.push(format!("Stage {s}: {} armed", p.def.name));
                }
                _ => {}
            }
        }
        if let Some(c) = cut {
            let before = self.mass_props();
            let dropped: f64 = self.parts[c..].iter().map(|p| p.mass()).sum();
            let removed_len: f64 = self.parts[c..].iter().map(|p| p.def.length).sum();
            self.parts.truncate(c);
            self.layout();
            let after = self.mass_props();
            // The remaining structure must not jump: its CoM in the *old* frame was
            // `after.com_y + removed_len`, so the tracked CoM moves by the difference.
            self.pending_com_shift += after.com_y + removed_len - before.com_y;
            self.last_com_y = after.com_y;
            events.push(format!(
                "Stage {s}: separation, dropped {:.1} t",
                dropped / 1000.0
            ));
        }
        events
    }

    /// Δv per remaining burn, bottom segment first. `pressure` is the current ambient
    /// pressure (for the "here" numbers), `p0` the reference surface pressure, `g` local gravity.
    pub fn delta_v(&self, pressure: f64, p0: f64, g: f64) -> Vec<StageDv> {
        let segs = self.segments();
        let nseg = segs.last().map_or(0, |s| s + 1);
        let mut out = Vec::new();
        let mut upper_mass: f64 = self.parts.iter().map(|p| p.mass()).sum();
        for seg in (0..nseg).rev() {
            let idx: Vec<usize> = (0..self.parts.len()).filter(|&i| segs[i] == seg).collect();
            let prop: f64 = idx.iter().map(|&i| self.parts[i].propellant).sum();
            let seg_mass: f64 = idx.iter().map(|&i| self.parts[i].mass()).sum();
            let mut f_vac = 0.0;
            let mut mdot = 0.0;
            let mut f_here = 0.0;
            for &i in &idx {
                if let Some(e) = &self.parts[i].def.engine {
                    let md = e.thrust_vac / (e.isp_vac * G0);
                    mdot += md;
                    f_vac += e.thrust_vac;
                    f_here += md * G0 * crate::propulsion::isp_at(e, pressure, p0);
                }
            }
            if mdot > 0.0 && prop > 0.0 {
                let m0 = upper_mass;
                let m1 = m0 - prop;
                let isp_vac = f_vac / (mdot * G0);
                let isp_here = f_here / (mdot * G0);
                let name = idx
                    .iter()
                    .find(|&&i| self.parts[i].def.engine.is_some())
                    .map(|&i| self.parts[i].def.name.clone())
                    .unwrap_or_default();
                out.push(StageDv {
                    label: name,
                    dv_vac: isp_vac * G0 * (m0 / m1).ln(),
                    dv_here: isp_here * G0 * (m0 / m1).ln(),
                    twr_here: f_here / (m0 * g.max(1e-9)),
                    burn_time: prop / mdot,
                    propellant: prop,
                    start_mass: m0,
                });
            }
            upper_mass -= seg_mass;
        }
        out
    }

    /// Body-frame position of a point on the axis, relative to the CoM.
    pub fn axis_point(&self, y: f64, com_y: f64) -> DVec3 {
        DVec3::new(0.0, y - com_y, 0.0)
    }

    pub fn nose(&self) -> DVec3 {
        self.attitude * DVec3::Y
    }

    /// Largest frontal area (m²).
    pub fn frontal_area(&self) -> f64 {
        let r = self
            .parts
            .iter()
            .map(|p| p.max_radius())
            .fold(0.0, f64::max);
        PI * r * r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::*;

    fn part(kind: PartKind, len: f64, dry: f64) -> Arc<PartDef> {
        Arc::new(PartDef {
            id: format!("{kind:?}"),
            name: format!("{kind:?}"),
            kind,
            length: len,
            radius_top: 1.0,
            radius_bottom: 1.0,
            dry_mass: dry,
            color: None,
            aero: AeroDef::default(),
            thermal: ThermalDef::default(),
            tank: if kind == PartKind::Tank {
                Some(TankDef {
                    propellant: 9_000.0,
                })
            } else {
                None
            },
            engine: if kind == PartKind::Engine {
                Some(EngineDef {
                    thrust_vac: 100_000.0,
                    isp_vac: 300.0,
                    isp_sl: 250.0,
                    min_throttle: 0.0,
                    gimbal_deg: 0.0,
                    ignitions: -1,
                    roll_control: false,
                })
            } else {
                None
            },
            parachute: None,
            fins: None,
            reaction_torque: 0.0,
            crash_tolerance: 8.0,
        })
    }

    #[test]
    fn rocket_equation() {
        let v = Vessel::new(
            "t".into(),
            vec![
                PartInstance::new(part(PartKind::Command, 1.0, 500.0), vec![], -1),
                PartInstance::new(part(PartKind::Tank, 4.0, 1_000.0), vec![], -1),
                PartInstance::new(part(PartKind::Engine, 1.0, 500.0), vec![], 0),
            ],
        );
        let dv = v.delta_v(0.0, 101_325.0, 9.81);
        assert_eq!(dv.len(), 1);
        let expected = 300.0 * G0 * (11_000.0f64 / 2_000.0).ln();
        assert!((dv[0].dv_vac - expected).abs() < 1e-6);
    }

    #[test]
    fn staging_drops_lower_segment() {
        let mut v = Vessel::new(
            "t".into(),
            vec![
                PartInstance::new(part(PartKind::Command, 1.0, 500.0), vec![], -1),
                PartInstance::new(part(PartKind::Decoupler, 0.2, 50.0), vec![], 0),
                PartInstance::new(part(PartKind::Tank, 4.0, 1_000.0), vec![], -1),
                PartInstance::new(part(PartKind::Engine, 1.0, 500.0), vec![], 1),
            ],
        );
        assert_eq!(v.next_stage, 1);
        v.stage();
        assert!(v.parts[3].engine_active);
        v.stage();
        assert_eq!(v.parts.len(), 1);
        assert!((v.mass_props().mass - 500.0).abs() < 1e-9);
        assert_eq!(v.parts[0].y0, 0.0);
    }
}
