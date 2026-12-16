//! Optional ascent guidance — a development and demo tool (`--autopilot`), and a reference
//! for what a good manual ascent looks like. It flies the same physics a player does,
//! using only the normal controls (throttle, staging and SAS attitude hold).

use crate::math::*;
use crate::sim::Simulation;
use crate::telemetry::telemetry;

#[derive(Clone, Debug)]
pub struct AscentGuidance {
    /// Target circular orbit altitude (m).
    pub target_altitude: f64,
    /// Altitude at which the pitch programme reaches horizontal (m).
    pub turn_end: f64,
    pub phase: u8,
}

impl Default for AscentGuidance {
    fn default() -> Self {
        AscentGuidance {
            target_altitude: 200_000.0,
            turn_end: 120_000.0,
            phase: 0,
        }
    }
}

impl AscentGuidance {
    pub fn done(&self) -> bool {
        self.phase >= 3
    }

    /// Call once per physics tick (or per frame) before advancing the simulation.
    pub fn update(&mut self, sim: &mut Simulation) {
        if self.done() || sim.vessel.destroyed.is_some() {
            return;
        }
        let t = telemetry(sim);
        if self.phase == 0 {
            sim.stage();
            sim.controls.throttle = 1.0;
            self.phase = 1;
        }
        let b = sim.vessel.ref_body;
        let (east, _north, up) = sim.system.enu(b, sim.vessel.r);
        let pitch = if t.altitude < 800.0 {
            90.0
        } else {
            (90.0
                - 88.0
                    * ((t.altitude - 800.0) / self.turn_end)
                        .clamp(0.0, 1.0)
                        .powf(0.5))
            .max(0.0)
        };
        let p = f64::to_radians(pitch);
        let mut dir = east * p.cos() + up * p.sin();
        if t.altitude > 60_000.0 {
            let pro = sim.vessel.v.normalize();
            if pro.dot(up) > dir.dot(up) {
                dir = pro;
            }
        }
        // Upper-stage closed-loop guidance: reach the target altitude with zero vertical speed.
        if self.phase >= 2 && t.altitude > 60_000.0 {
            let r = sim.vessel.r.length();
            let a_thrust = (t.thrust / t.mass).max(0.1);
            let a_v = 0.000_25 * (self.target_altitude - t.altitude) - 0.035 * t.vertical_speed;
            let need = a_v + t.local_g - t.horizontal_speed.powi(2) / r;
            let s = (need / a_thrust).clamp(-0.4, 0.9);
            let fwd = (sim.vessel.v - up * sim.vessel.v.dot(up)).normalize();
            dir = fwd * (1.0 - s * s).sqrt() + up * s;
        }
        let y = dir.normalize();
        let x = up.cross(east).cross(y).normalize_or(DVec3::X);
        let z = x.cross(y);
        sim.hold_attitude(DQuat::from_mat3(&DMat3::from_cols(x, y, z)).normalize());

        let burning = sim.vessel.parts.iter().any(|p| p.engine_burning);
        if self.phase == 1 && !burning && sim.vessel.landed.is_none() {
            sim.stage();
            self.phase = 2;
        } else if self.phase == 2 && t.periapsis_alt > self.target_altitude * 0.92 {
            sim.controls.throttle = 0.0;
            sim.controls.sas = crate::control::SasMode::Prograde;
            sim.log("Autopilot: orbit achieved");
            self.phase = 3;
        }
    }
}
