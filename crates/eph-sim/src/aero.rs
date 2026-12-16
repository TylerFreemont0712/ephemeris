//! Aerodynamics.
//!
//! Per-part model, cheap enough to run every physics tick:
//! * **Axial drag** from the leading part's drag coefficient over the largest frontal area,
//!   with a transonic drag-rise curve, plus skin friction over the wetted area.
//! * **Normal force** per part: slender-body potential lift on changing cross-sections (nose
//!   cones are destabilising, boat-tails stabilising) plus viscous cross-flow drag on the
//!   side area.
//! * **Fins**: lift-curve slope times planform area, with post-stall flat-plate behaviour.
//! * **Parachutes**: canopy drag at the attachment point.
//!
//! Each part sees its *local* airflow including the vessel's rotation, which gives
//! aerodynamic damping for free. All forces act at part positions, so centre of pressure,
//! static margin and aerodynamic torque emerge from the geometry.

use crate::math::*;
use crate::parts::PartKind;
use crate::vessel::Vessel;
use std::f64::consts::PI;

/// Transonic drag-rise multiplier on axial drag versus Mach number.
const MACH_DRAG: [(f64, f64); 9] = [
    (0.0, 1.0),
    (0.6, 1.0),
    (0.85, 1.15),
    (1.0, 1.75),
    (1.2, 1.9),
    (1.5, 1.7),
    (2.5, 1.35),
    (5.0, 1.1),
    (10.0, 1.0),
];

const SKIN_FRICTION_CF: f64 = 0.003;

#[derive(Clone, Copy, Debug, Default)]
pub struct AeroResult {
    /// Total aerodynamic force (body frame, N).
    pub force: DVec3,
    /// Torque about the CoM (body frame, N·m).
    pub torque: DVec3,
    pub mach: f64,
    pub dynamic_pressure: f64,
    /// Angle of attack: angle between nose and velocity relative to the air (rad).
    pub aoa: f64,
    /// Drag along the airflow (N).
    pub drag: f64,
    /// Centre of pressure along the axis (vessel frame, m), when defined.
    pub cop_y: Option<f64>,
}

/// `v_air`: vessel velocity relative to the air mass, body frame. `omega`: body rates.
pub fn compute(
    vessel: &Vessel,
    com_y: f64,
    v_air: DVec3,
    omega: DVec3,
    rho: f64,
    sound: f64,
) -> AeroResult {
    let speed = v_air.length();
    if speed < 1e-3 || rho <= 0.0 || vessel.parts.is_empty() {
        return AeroResult::default();
    }
    let q = 0.5 * rho * speed * speed;
    let mach = if sound > 0.0 { speed / sound } else { 0.0 };
    let u = v_air / speed;
    let cos_a = u.y.clamp(-1.0, 1.0);
    let aoa = cos_a.acos();

    let mut force = DVec3::ZERO;
    let mut torque = DVec3::ZERO;
    let mut normal_sum = 0.0;
    let mut normal_moment = 0.0;

    // Axial drag from the leading face.
    let lead = if cos_a >= 0.0 {
        &vessel.parts[0]
    } else {
        vessel.parts.last().unwrap()
    };
    let cd_lead = if cos_a >= 0.0 {
        lead.def.aero.nose_cd
    } else {
        lead.def.aero.tail_cd
    };
    let mach_mult = lerp_table(&MACH_DRAG, mach);
    let axial = q * vessel.frontal_area() * cd_lead * mach_mult * cos_a.abs();
    let wetted: f64 = vessel
        .parts
        .iter()
        .map(|p| 2.0 * PI * p.mean_radius() * p.def.length)
        .sum();
    let friction = q * wetted * SKIN_FRICTION_CF;
    force += -u * (axial + friction);

    for p in &vessel.parts {
        let pos = vessel.axis_point(p.center_y(), com_y);
        let v_loc = v_air + omega.cross(pos);
        let s_loc = v_loc.length();
        if s_loc < 1e-3 {
            continue;
        }
        let q_loc = 0.5 * rho * s_loc * s_loc;
        let v_perp = DVec3::new(v_loc.x, 0.0, v_loc.z);
        let perp = v_perp.length();
        if perp > 1e-6 {
            let dir = -v_perp / perp;
            let sin_a = perp / s_loc;
            let cos_l = (v_loc.y / s_loc).abs();
            let a_top = PI * p.def.radius_top.powi(2);
            let a_bot = PI * p.def.radius_bottom.powi(2);
            // Slender-body potential term acts where the area changes; nose cones flare
            // downward (positive), boat-tails narrow (negative). Sign follows the flow direction.
            let flare = if v_loc.y >= 0.0 {
                a_bot - a_top
            } else {
                a_top - a_bot
            };
            let potential = q_loc * 2.0 * flare * sin_a * cos_l;
            let side = 2.0 * p.mean_radius() * p.def.length;
            let crossflow = q_loc * p.def.aero.cross_cd * side * sin_a * sin_a;
            let n = potential + crossflow;
            let f = dir * n;
            // Potential lift acts near the shoulder of a cone; use the end facing the flow.
            let at_y = if potential.abs() > crossflow.abs() {
                if v_loc.y >= 0.0 {
                    p.y0 + p.def.length * 0.33
                } else {
                    p.y0 + p.def.length * 0.67
                }
            } else {
                p.center_y()
            };
            let at = vessel.axis_point(at_y, com_y);
            force += f;
            torque += at.cross(f);
            normal_sum += n;
            normal_moment += n * at_y;
        }

        for fin in &p.radial {
            if let Some(fd) = &fin.fins {
                let at_y = p.y0 + fd.chord * 0.5;
                let at = vessel.axis_point(at_y, com_y);
                let vf = v_air + omega.cross(at);
                let sf = vf.length();
                let vp = DVec3::new(vf.x, 0.0, vf.z);
                let pf = vp.length();
                if sf > 1e-3 && pf > 1e-6 {
                    let sin_a = pf / sf;
                    let cos_l = (vf.y / sf).abs();
                    let qf = 0.5 * rho * sf * sf;
                    let n = qf * fd.area * (fd.cn_alpha * sin_a * cos_l + 1.2 * sin_a * sin_a);
                    let f = -vp / pf * n;
                    force += f;
                    torque += at.cross(f);
                    normal_sum += n;
                    normal_moment += n * at_y;
                    // Fin drag along the flow.
                    force += -vf / sf * qf * fd.area * 0.02;
                }
            }
        }

        if p.def.kind == PartKind::Parachute
            && p.chute_open > 0.0
            && let Some(c) = &p.def.parachute
        {
            let at = vessel.axis_point(p.top_y() + 2.0, com_y);
            let f = -u * q * c.cd * c.area * p.chute_open;
            force += f;
            torque += at.cross(f);
        }
    }

    let drag = -force.dot(u);
    AeroResult {
        force,
        torque,
        mach,
        dynamic_pressure: q,
        aoa,
        drag,
        cop_y: if normal_sum.abs() > 1e-6 {
            Some(normal_moment / normal_sum)
        } else {
            None
        },
    }
}
