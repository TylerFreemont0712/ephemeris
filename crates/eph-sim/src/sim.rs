//! The simulation loop: full rigid-body physics at low warp, adaptive on-rails propagation
//! at high warp, staging, ground contact and sphere-of-influence changes.

use crate::aero::{self, AeroResult};
use crate::atmosphere::AtmoState;
use crate::control::{Controls, SasMode, sas_torque};
use crate::data::{ScenarioDef, StartDef};
use crate::gravity;
use crate::heating;
use crate::integrator::{Dopri5, State, rk4_step};
use crate::math::*;
use crate::orbit::orbit_from_state;
use crate::parts::PartKind;
use crate::propulsion;
use crate::system::SolarSystem;
use crate::vessel::{Landed, Vessel};
use crate::weather::Weather;

/// Time-warp multipliers. Levels up to [`PHYSICS_WARP_MAX`] run full physics.
pub const WARP_LEVELS: [f64; 11] = [
    1.0,
    2.0,
    3.0,
    4.0,
    10.0,
    50.0,
    100.0,
    1_000.0,
    10_000.0,
    100_000.0,
    1_000_000.0,
];
pub const PHYSICS_WARP_MAX: usize = 3;
/// Fixed physics tick (s).
pub const PHYSICS_DT: f64 = 0.02;
const MAX_STEPS_PER_FRAME: usize = 400;

#[derive(Clone, Debug)]
pub struct Event {
    pub time: f64,
    pub text: String,
}

/// Things measured during the last physics tick, for the HUD.
#[derive(Clone, Copy, Debug, Default)]
pub struct Diagnostics {
    pub aero: AeroResult,
    pub atmo: AtmoState,
    pub thrust: f64,
    pub mdot: f64,
    /// Non-gravitational acceleration (what an accelerometer reads), inertial.
    pub proper_accel: DVec3,
    pub heat_flux: f64,
    pub wind_enu: DVec3,
    pub control_authority: DVec3,
    pub lead_part: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlightStats {
    pub max_q: f64,
    pub max_g: f64,
    pub max_mach: f64,
    pub max_heat_flux: f64,
    pub max_altitude: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Perf {
    pub physics_steps: usize,
    pub rails_evals: u64,
    pub rails_chunks: usize,
}

pub struct Simulation {
    pub system: SolarSystem,
    pub vessel: Vessel,
    pub time: f64,
    pub start_time: f64,
    pub controls: Controls,
    pub weather: Weather,
    pub warp_index: usize,
    pub events: Vec<Event>,
    pub scenario_name: String,
    pub diag: Diagnostics,
    pub stats: FlightStats,
    pub perf: Perf,
    accumulator: f64,
    rails: Dopri5,
    sas_target: Option<DQuat>,
    p0: f64,
}

impl Simulation {
    pub fn new(system: SolarSystem, mut vessel: Vessel, sc: &ScenarioDef) -> Result<Self, String> {
        let t = sc.time;
        match &sc.start {
            StartDef::Pad {
                body,
                latitude_deg,
                longitude_deg,
                heading_deg,
            } => {
                let b = system
                    .find(body)
                    .ok_or_else(|| format!("unknown body {body}"))?;
                let mp = vessel.mass_props();
                let r = system.surface_point(
                    b,
                    latitude_deg.to_radians(),
                    longitude_deg.to_radians(),
                    mp.com_y,
                    t,
                );
                let (east, north, up) = system.enu(b, r);
                let h = heading_deg.to_radians();
                let z = north * h.cos() + east * h.sin();
                let x = up.cross(z);
                let att = DQuat::from_mat3(&DMat3::from_cols(x, up, z)).normalize();
                let w = system.angular_velocity(b);
                let rot = system.rotation(b, t);
                vessel.ref_body = b;
                vessel.r = r;
                vessel.v = w.cross(r);
                vessel.attitude = att;
                vessel.omega = att.inverse() * w;
                vessel.landed = Some(Landed {
                    pos_bf: rot.inverse() * r,
                    att_bf: rot.inverse() * att,
                });
            }
            StartDef::Orbit {
                body,
                altitude,
                inclination_deg,
            } => {
                let b = system
                    .find(body)
                    .ok_or_else(|| format!("unknown body {body}"))?;
                let bd = &system.bodies[b];
                let rr = bd.radius + altitude;
                let vc = (bd.gm / rr).sqrt();
                let eq = DQuat::from_rotation_x(bd.axial_tilt);
                let i = inclination_deg.to_radians();
                let r = eq * DVec3::new(rr, 0.0, 0.0);
                let v = eq * DVec3::new(0.0, vc * i.cos(), vc * i.sin());
                let y = v.normalize();
                let z = -r.normalize();
                let x = y.cross(z);
                vessel.ref_body = b;
                vessel.r = r;
                vessel.v = v;
                vessel.attitude = DQuat::from_mat3(&DMat3::from_cols(x, y, z)).normalize();
                vessel.omega = DVec3::ZERO;
            }
        }
        let p0 = system.bodies[vessel.ref_body]
            .atmosphere
            .as_ref()
            .map_or(101_325.0, |a| a.surface_pressure());
        let mut sim = Simulation {
            system,
            vessel,
            time: t,
            start_time: t,
            controls: Controls {
                sas: SasMode::Hold,
                ..Default::default()
            },
            weather: sc.weather.clone(),
            warp_index: 0,
            events: Vec::new(),
            scenario_name: sc.name.clone(),
            diag: Diagnostics::default(),
            stats: FlightStats::default(),
            perf: Perf::default(),
            accumulator: 0.0,
            rails: Dopri5::default(),
            sas_target: None,
            p0,
        };
        sim.log(format!("{} loaded: {}", sc.name, sim.vessel.name));
        Ok(sim)
    }

    pub fn log(&mut self, text: impl Into<String>) {
        self.events.push(Event {
            time: self.time,
            text: text.into(),
        });
        if self.events.len() > 64 {
            self.events.remove(0);
        }
    }

    pub fn warp(&self) -> f64 {
        WARP_LEVELS[self.warp_index]
    }

    pub fn on_rails(&self) -> bool {
        self.warp_index > PHYSICS_WARP_MAX
    }

    /// Why high (on-rails) warp is not allowed right now, if it isn't.
    pub fn rails_blocker(&self) -> Option<&'static str> {
        if self.vessel.destroyed.is_some() {
            return Some("Vessel destroyed");
        }
        if self.vessel.landed.is_some() {
            return if self.vessel.parts.iter().any(|p| p.engine_burning) {
                Some("Cannot warp while engines are running")
            } else {
                None
            };
        }
        if self.controls.throttle > 0.0 && self.vessel.parts.iter().any(|p| p.engine_burning) {
            return Some("Cannot warp while thrusting");
        }
        let body = &self.system.bodies[self.vessel.ref_body];
        let alt = self.vessel.r.length() - body.radius;
        if let Some(a) = &body.atmosphere
            && alt < a.rails_limit()
        {
            return Some("Cannot time-warp in the atmosphere");
        }
        None
    }

    pub fn set_warp(&mut self, idx: usize) {
        let idx = idx.min(WARP_LEVELS.len() - 1);
        if idx > PHYSICS_WARP_MAX
            && let Some(why) = self.rails_blocker()
        {
            self.log(why);
            return;
        }
        if idx > PHYSICS_WARP_MAX && !self.on_rails() {
            // Entering rails: freeze rotation like a real spacecraft parking its wheels.
            if self.vessel.landed.is_none() {
                self.vessel.omega = DVec3::ZERO;
            }
            self.accumulator = 0.0;
        }
        self.warp_index = idx;
    }

    /// Engage SAS hold on a specific attitude (used by autopilots and scripted tests).
    pub fn hold_attitude(&mut self, target: DQuat) {
        self.controls.sas = SasMode::Hold;
        self.sas_target = Some(target);
    }

    pub fn stage(&mut self) {
        let ev = self.vessel.stage();
        for e in ev {
            self.log(e);
        }
    }

    /// Advance by `real_dt` seconds of wall-clock time (scaled by the warp factor).
    pub fn advance(&mut self, real_dt: f64) {
        self.perf = Perf::default();
        if self.vessel.destroyed.is_some() {
            return;
        }
        let real_dt = real_dt.clamp(0.0, 0.1);
        if !self.on_rails() {
            self.accumulator += real_dt * self.warp();
            let mut steps = 0;
            while self.accumulator >= PHYSICS_DT && steps < MAX_STEPS_PER_FRAME {
                self.physics_step(PHYSICS_DT);
                self.accumulator -= PHYSICS_DT;
                steps += 1;
                if self.vessel.destroyed.is_some() {
                    break;
                }
            }
            if steps == MAX_STEPS_PER_FRAME {
                self.accumulator = 0.0;
            }
            self.perf.physics_steps = steps;
        } else {
            if let Some(why) = self.rails_blocker() {
                self.log(why);
                self.warp_index = 0;
                return;
            }
            self.rails_advance(real_dt * self.warp());
        }
    }

    fn p0(&self) -> f64 {
        self.p0
    }

    // ------------------------------------------------------------------ rails

    fn rails_advance(&mut self, dt: f64) {
        let target = self.time + dt;
        let evals0 = self.rails.evaluations;
        let mut chunks = 0;
        while self.time < target && chunks < 2_000 {
            chunks += 1;
            let b = self.vessel.ref_body;
            if let Some(l) = self.vessel.landed {
                self.time = target;
                self.place_landed(l);
                break;
            }
            let body = &self.system.bodies[b];
            let r = self.vessel.r;
            let v = self.vessel.v;
            let speed = v.length().max(1.0);
            let alt = r.length() - body.radius;
            let floor = body.atmosphere.as_ref().map_or(0.0, |a| a.rails_limit());
            let mut chunk = target - self.time;

            // Approaching the atmosphere or surface? Take shrinking steps and hand over to physics.
            let info = orbit_from_state(r, v, body.gm);
            if info.periapsis - body.radius < floor + 1_000.0 {
                if alt - floor < 1_000.0 {
                    self.warp_index = 0;
                    self.log(if body.atmosphere.is_some() {
                        "Entering atmosphere: time warp stopped"
                    } else {
                        "Approaching surface: time warp stopped"
                    });
                    break;
                }
                chunk = chunk.min((0.5 * (alt - floor) / speed).max(1.0));
            }
            // Sphere-of-influence boundaries.
            if body.soi.is_finite() {
                chunk = chunk.min((0.5 * (body.soi - r.length()) / speed).max(1.0));
            }
            let kids: Vec<usize> = self.system.children(b).collect();
            for c in kids {
                let (rc, vc) = self.system.relative_state(c, b, self.time);
                let d = (r - rc).length() - self.system.bodies[c].soi;
                let rel = (v - vc).length().max(1.0);
                chunk = chunk.min((0.5 * d / rel).max(1.0));
            }
            chunk = chunk.min(target - self.time);

            let sys = &self.system;
            let t0 = self.time;
            let s = self
                .rails
                .propagate(State { r, v }, t0, t0 + chunk, &mut |t, r, _v| {
                    gravity::acceleration(sys, b, r, t)
                });
            self.vessel.r = s.r;
            self.vessel.v = s.v;
            self.time = t0 + chunk;
            self.check_soi();
        }
        self.perf.rails_evals = self.rails.evaluations - evals0;
        self.perf.rails_chunks = chunks;
    }

    fn place_landed(&mut self, l: Landed) {
        let b = self.vessel.ref_body;
        let rot = self.system.rotation(b, self.time);
        let w = self.system.angular_velocity(b);
        self.vessel.r = rot * l.pos_bf;
        self.vessel.v = w.cross(self.vessel.r);
        self.vessel.attitude = (rot * l.att_bf).normalize();
        self.vessel.omega = self.vessel.attitude.inverse() * w;
    }

    fn check_soi(&mut self) {
        let b = self.vessel.ref_body;
        let r = self.vessel.r;
        let body = &self.system.bodies[b];
        if let Some(p) = body.parent
            && r.length() > body.soi
        {
            self.rebase(p);
            return;
        }
        let kids: Vec<usize> = self.system.children(b).collect();
        for c in kids {
            let (rc, _) = self.system.relative_state(c, b, self.time);
            if (r - rc).length() < self.system.bodies[c].soi {
                self.rebase(c);
                return;
            }
        }
    }

    fn rebase(&mut self, new_ref: usize) {
        let old = self.vessel.ref_body;
        let (dr, dv) = self.system.relative_state(old, new_ref, self.time);
        self.vessel.r += dr;
        self.vessel.v += dv;
        self.vessel.ref_body = new_ref;
        self.rails.h = 10.0;
        self.p0 = self.system.bodies[new_ref]
            .atmosphere
            .as_ref()
            .map_or(101_325.0, |a| a.surface_pressure());
        let name = self.system.bodies[new_ref].name.clone();
        self.log(format!("Entered the sphere of influence of {name}"));
    }

    // ---------------------------------------------------------------- physics

    fn physics_step(&mut self, dt: f64) {
        let t = self.time;
        let b = self.vessel.ref_body;

        // Keep the structure continuous while the CoM moves (propellant drain, staging).
        let mp = self.vessel.mass_props();
        let shift = mp.com_y - self.vessel.last_com_y + self.vessel.pending_com_shift;
        if shift != 0.0 && self.vessel.landed.is_none() {
            self.vessel.r += self.vessel.attitude * DVec3::new(0.0, shift, 0.0);
        }
        self.vessel.pending_com_shift = 0.0;
        self.vessel.last_com_y = mp.com_y;

        // Environment.
        let body = &self.system.bodies[b];
        let radius = body.radius;
        let r = self.vessel.r;
        let v = self.vessel.v;
        let att = self.vessel.attitude;
        let w_planet = self.system.angular_velocity(b);
        let (lat, lon, alt) = self.system.lat_lon_alt(b, r, t);
        let atmo = body
            .atmosphere
            .as_ref()
            .map_or(AtmoState::VACUUM, |a| a.sample(alt));
        let wind_enu = if atmo.density > 0.0 {
            self.weather.wind_enu(lat, lon, alt, t)
        } else {
            DVec3::ZERO
        };
        let (e_dir, n_dir, u_dir) = self.system.enu(b, r);
        let wind = e_dir * wind_enu.x + n_dir * wind_enu.y + u_dir * wind_enu.z;
        let v_air = v - (w_planet.cross(r) + wind);
        let v_air_body = att.inverse() * v_air;

        // Engines.
        let p0 = self.p0();
        let segs = self.vessel.segments();
        let mut seg_prop = vec![0.0; segs.last().map_or(1, |s| s + 1)];
        for (i, p) in self.vessel.parts.iter().enumerate() {
            seg_prop[segs[i]] += p.propellant;
        }
        let mut thrust_total = 0.0;
        let mut mdot_seg = vec![0.0; seg_prop.len()];
        let mut gimbal_py = 0.0;
        let mut gimbal_roll = 0.0;
        let mut logs: Vec<String> = Vec::new();
        let throttle = self.controls.throttle;
        for (i, p) in self.vessel.parts.iter_mut().enumerate() {
            let Some(e) = p.def.engine.clone() else {
                continue;
            };
            if !p.engine_active {
                continue;
            }
            if throttle > 0.0 && !p.engine_burning {
                if seg_prop[segs[i]] <= 0.0 {
                    continue;
                }
                if p.ignitions_left == 0 {
                    p.engine_active = false;
                    logs.push(format!("{}: no ignitions left", p.def.name));
                    continue;
                }
                if p.ignitions_left > 0 {
                    p.ignitions_left -= 1;
                }
                p.engine_burning = true;
                logs.push(format!("{} ignition", p.def.name));
            } else if throttle <= 0.0 && p.engine_burning {
                p.engine_burning = false;
                logs.push(format!("{} shutdown", p.def.name));
            }
            if p.engine_burning {
                if seg_prop[segs[i]] <= 0.0 {
                    p.engine_burning = false;
                    logs.push(format!("{} flameout: propellant depleted", p.def.name));
                    continue;
                }
                let (f, md) = propulsion::thrust(&e, throttle, atmo.pressure, p0);
                thrust_total += f;
                mdot_seg[segs[i]] += md;
                let arm = (p.y0 - mp.com_y).abs();
                let g = e.gimbal_deg.to_radians().sin();
                gimbal_py += f * g * arm;
                if e.roll_control {
                    gimbal_roll += f * g * p.def.radius_bottom * 0.5;
                }
            }
        }
        for l in logs {
            self.log(l);
        }

        // Aerodynamics.
        let aero = aero::compute(
            &self.vessel,
            mp.com_y,
            v_air_body,
            self.vessel.omega,
            atmo.density,
            atmo.speed_of_sound,
        );

        // Attitude control.
        let rw: f64 = self
            .vessel
            .parts
            .iter()
            .map(|p| p.def.reaction_torque)
            .sum();
        let authority = DVec3::new(rw + gimbal_py, rw + gimbal_roll, rw + gimbal_py);
        let tau_ctrl = if self.controls.has_rotation_input() {
            self.sas_target = None;
            self.controls.rotation_vector() * authority
        } else {
            let mode = self.controls.sas;
            let target_dir = match mode {
                SasMode::Prograde => Some(v),
                SasMode::Retrograde => Some(-v),
                SasMode::SurfacePrograde => Some(v_air),
                SasMode::SurfaceRetrograde => Some(-v_air),
                SasMode::Normal => Some(r.cross(v)),
                SasMode::AntiNormal => Some(-r.cross(v)),
                SasMode::RadialOut => Some(r - v * (r.dot(v) / v.length_squared().max(1e-9))),
                SasMode::RadialIn => Some(-(r - v * (r.dot(v) / v.length_squared().max(1e-9)))),
                _ => None,
            };
            match (mode, target_dir) {
                (SasMode::Off, _) => DVec3::ZERO,
                (_, Some(d)) if d.length_squared() > 1e-6 => {
                    self.sas_target = None;
                    sas_torque(
                        nose_error(att, d),
                        self.vessel.omega,
                        authority,
                        mp.inertia,
                        true,
                    )
                }
                _ => {
                    let target = *self.sas_target.get_or_insert(att);
                    sas_torque(
                        attitude_error(att, target),
                        self.vessel.omega,
                        authority,
                        mp.inertia,
                        false,
                    )
                }
            }
        };

        let force_body = DVec3::Y * thrust_total + aero.force;
        let proper_accel = att * force_body / mp.mass;
        let torque = tau_ctrl + aero.torque;

        // Parachutes.
        let airspeed = v_air.length();
        let mut chute_logs = Vec::new();
        for p in self.vessel.parts.iter_mut() {
            if let (PartKind::Parachute, Some(c)) = (p.def.kind, &p.def.parachute) {
                if p.chute_armed
                    && p.chute_open < 1.0
                    && atmo.density > 0.0
                    && airspeed < c.max_deploy_speed
                {
                    if p.chute_open == 0.0 {
                        chute_logs.push(format!("{} deploying", p.def.name));
                    }
                    p.chute_open = (p.chute_open + dt / 3.0).min(1.0);
                }
                if p.chute_open > 0.0 && airspeed > c.max_deploy_speed * 1.6 {
                    p.chute_open = 0.0;
                    p.chute_armed = false;
                    chute_logs.push(format!("{} torn off by the airflow!", p.def.name));
                }
            }
        }
        for l in chute_logs {
            self.log(l);
        }

        // Propellant consumption.
        for (s, &md) in mdot_seg.iter().enumerate() {
            if md <= 0.0 || seg_prop[s] <= 0.0 {
                continue;
            }
            let burn = (md * dt).min(seg_prop[s]);
            let frac = burn / seg_prop[s];
            for (i, p) in self.vessel.parts.iter_mut().enumerate() {
                if segs[i] == s {
                    p.propellant -= p.propellant * frac;
                }
            }
        }

        // Heating.
        let lead = if v_air_body.y >= 0.0 {
            0
        } else {
            self.vessel.parts.len() - 1
        };
        let flux = heating::stagnation_flux(
            atmo.density,
            airspeed,
            self.vessel.parts[lead].def.aero.nose_radius,
        );
        let amb_t = if atmo.density > 0.0 {
            atmo.temperature
        } else {
            250.0
        };
        let mut failed = None;
        for (i, p) in self.vessel.parts.iter_mut().enumerate() {
            let h = heating::update_part(p, flux, amb_t, dt, i == lead);
            if h.failed && failed.is_none() {
                failed = Some(format!(
                    "{} overheated ({:.0} K) and failed",
                    p.def.name, p.temperature
                ));
            }
        }
        if let Some(f) = failed {
            self.log(f.clone());
            self.vessel.destroyed = Some(f);
        }

        // Diagnostics & records.
        self.diag = Diagnostics {
            aero,
            atmo,
            thrust: thrust_total,
            mdot: mdot_seg.iter().sum(),
            proper_accel,
            heat_flux: flux,
            wind_enu,
            control_authority: authority,
            lead_part: lead,
        };
        let g_load = proper_accel.length() / G0;
        self.stats.max_q = self.stats.max_q.max(aero.dynamic_pressure);
        self.stats.max_mach = self.stats.max_mach.max(aero.mach);
        self.stats.max_heat_flux = self.stats.max_heat_flux.max(flux);
        self.stats.max_altitude = self.stats.max_altitude.max(alt);

        // Landed: stay put unless the net force lifts us off.
        if let Some(l) = self.vessel.landed {
            let g = gravity::acceleration(&self.system, b, r, t);
            let a_surface = w_planet.cross(w_planet.cross(r));
            let net = proper_accel + g - a_surface;
            if net.dot(u_dir) > 0.0 && thrust_total > 0.0 {
                self.vessel.landed = None;
                self.log("Liftoff!");
            } else {
                self.time += dt;
                self.place_landed(l);
                return;
            }
        }
        self.stats.max_g = self.stats.max_g.max(g_load);

        // Translation (RK4, gravity re-evaluated at each stage; other forces held over the tick).
        let sys = &self.system;
        let s = rk4_step(State { r, v }, t, dt, &mut |tt, rr, _vv| {
            gravity::acceleration(sys, b, rr, tt) + proper_accel
        });
        self.vessel.r = s.r;
        self.vessel.v = s.v;

        // Rotation (Euler's equations, semi-implicit).
        let inertia = mp.inertia;
        let w = self.vessel.omega;
        let iw = w * inertia;
        let wdot = (torque - w.cross(iw)) / inertia;
        let mut w_new = w + wdot * dt;
        if w_new.length() > 20.0 {
            w_new = w_new.normalize() * 20.0;
        }
        self.vessel.omega = w_new;
        self.vessel.attitude = (att * DQuat::from_scaled_axis(w_new * dt)).normalize();
        self.time += dt;

        self.check_ground(radius);
        self.check_soi();
    }

    fn check_ground(&mut self, radius: f64) {
        let mp = self.vessel.mass_props();
        let att = self.vessel.attitude;
        let bottom = att * DVec3::new(0.0, -mp.com_y, 0.0);
        let top = att * DVec3::new(0.0, self.vessel.height() - mp.com_y, 0.0);
        let r = self.vessel.r;
        let alt_b = (r + bottom).length() - radius;
        let alt_t = (r + top).length() - radius;
        let min_alt = alt_b.min(alt_t);
        if min_alt >= 0.0 {
            return;
        }
        let b = self.vessel.ref_body;
        let w = self.system.angular_velocity(b);
        let v_rel = self.vessel.v - w.cross(r);
        let speed = v_rel.length();
        let part = if alt_b <= alt_t {
            self.vessel.parts.len() - 1
        } else {
            0
        };
        let tol = self.vessel.parts[part].def.crash_tolerance;
        let body_name = self.system.bodies[b].name.clone();
        if speed > tol {
            let msg = format!(
                "{} hit {body_name} at {speed:.1} m/s (tolerance {tol:.0} m/s) — vessel destroyed",
                self.vessel.parts[part].def.name
            );
            self.log(msg.clone());
            self.vessel.destroyed = Some(msg);
            return;
        }
        let up = r.normalize();
        self.vessel.r = r + up * (-min_alt);
        let rot = self.system.rotation(b, self.time);
        self.vessel.landed = Some(Landed {
            pos_bf: rot.inverse() * self.vessel.r,
            att_bf: rot.inverse() * att,
        });
        self.vessel.v = w.cross(self.vessel.r);
        self.vessel.omega = att.inverse() * w;
        self.log(format!("Touchdown on {body_name} at {speed:.1} m/s"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
    }

    #[test]
    fn rocket_sits_on_pad_without_thrust() {
        let mut sim = crate::data::load_scenario(&data_dir(), "launch").unwrap();
        let alt0 = sim.vessel.r.length();
        for _ in 0..600 {
            sim.advance(0.1);
        }
        assert!(sim.vessel.landed.is_some());
        assert!((sim.vessel.r.length() - alt0).abs() < 1e-3);
        assert!(sim.vessel.destroyed.is_none());
    }

    #[test]
    fn rocket_lifts_off_and_climbs() {
        let mut sim = crate::data::load_scenario(&data_dir(), "launch").unwrap();
        sim.stage();
        sim.controls.throttle = 1.0;
        for _ in 0..(20.0 / PHYSICS_DT) as usize {
            sim.physics_step(PHYSICS_DT);
        }
        let (_, _, alt) = sim
            .system
            .lat_lon_alt(sim.vessel.ref_body, sim.vessel.r, sim.time);
        assert!(sim.vessel.landed.is_none());
        assert!(sim.vessel.destroyed.is_none(), "{:?}", sim.vessel.destroyed);
        // ~1.3 TWR: roughly 0.5 * 3 m/s² * 20² ≈ 600 m.
        assert!(alt > 300.0 && alt < 2_000.0, "alt {alt}");
        // Hold SAS keeps it pointing up.
        let up = sim.vessel.r.normalize();
        assert!(sim.vessel.nose().dot(up) > 0.99);
    }

    #[test]
    fn orbit_on_rails_is_stable() {
        let mut sim = crate::data::load_scenario(&data_dir(), "orbit").unwrap();
        let body = &sim.system.bodies[sim.vessel.ref_body];
        let info0 = orbit_from_state(sim.vessel.r, sim.vessel.v, body.gm);
        sim.set_warp(9); // 100,000x
        assert!(sim.on_rails());
        for _ in 0..60 {
            sim.advance(0.1); // ~10 simulated days total
        }
        let body = &sim.system.bodies[sim.vessel.ref_body];
        let info1 = orbit_from_state(sim.vessel.r, sim.vessel.v, body.gm);
        assert_eq!(sim.vessel.ref_body, sim.system.find("Earth").unwrap());
        // J2 and lunisolar perturbations move things a little, but not a lot.
        assert!(
            (info1.sma - info0.sma).abs() < 5_000.0,
            "sma drift {}",
            info1.sma - info0.sma
        );
    }

    #[test]
    fn default_rocket_reaches_orbit() {
        let mut sim = crate::data::load_scenario(&data_dir(), "launch").unwrap();
        let mut ap = crate::autopilot::AscentGuidance::default();
        while !ap.done() && sim.vessel.destroyed.is_none() && sim.time - sim.start_time < 1_200.0 {
            ap.update(&mut sim);
            sim.physics_step(PHYSICS_DT);
        }
        let t = crate::telemetry::telemetry(&sim);
        assert!(sim.vessel.destroyed.is_none(), "{:?}", sim.vessel.destroyed);
        assert_eq!(
            t.situation, "ORBITING",
            "Ap {} Pe {}",
            t.apoapsis_alt, t.periapsis_alt
        );
        assert!(
            (t.orbit.inc.to_degrees() - 28.6).abs() < 1.0,
            "inc {}",
            t.orbit.inc.to_degrees()
        );
    }

    #[test]
    fn heading_on_pad_points_east() {
        let sim = crate::data::load_scenario(&data_dir(), "launch").unwrap();
        let (east, _, up) = sim.system.enu(sim.vessel.ref_body, sim.vessel.r);
        assert!(sim.vessel.nose().dot(up) > 0.9999);
        assert!((sim.vessel.attitude * DVec3::Z).dot(east) > 0.9999);
    }
}
