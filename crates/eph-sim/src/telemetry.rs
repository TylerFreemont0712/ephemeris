//! A flat snapshot of everything worth displaying — the HUD reads only this.

use crate::control::SasMode;
use crate::math::*;
use crate::orbit::{OrbitInfo, orbit_from_state};
use crate::sim::{PHYSICS_WARP_MAX, Simulation};
use crate::vessel::StageDv;

#[derive(Clone, Debug, Default)]
pub struct Telemetry {
    pub time: f64,
    pub met: f64,
    pub warp: f64,
    pub on_rails: bool,
    pub body: String,
    pub situation: &'static str,
    pub destroyed: Option<String>,

    pub altitude: f64,
    pub latitude: f64,
    pub longitude: f64,
    pub vertical_speed: f64,
    pub surface_speed: f64,
    pub horizontal_speed: f64,
    pub orbital_speed: f64,
    pub pitch: f64,
    pub heading: f64,
    pub angular_rate: f64,

    pub mach: f64,
    pub dynamic_pressure: f64,
    pub aoa: f64,
    pub g_load: f64,
    pub drag: f64,
    pub static_margin: Option<f64>,
    pub heat_flux: f64,
    pub lead_part: String,
    pub lead_temp: f64,
    pub lead_max_temp: f64,
    pub ablator: f64,
    pub ablator_max: f64,

    pub pressure: f64,
    pub density: f64,
    pub temperature: f64,
    pub speed_of_sound: f64,
    pub wind_speed: f64,
    /// Direction the wind blows *from*, degrees clockwise from north.
    pub wind_from: f64,

    pub orbit: OrbitInfo,
    pub apoapsis_alt: f64,
    pub periapsis_alt: f64,
    pub soi: f64,

    pub mass: f64,
    pub propellant: f64,
    pub thrust: f64,
    pub twr: f64,
    pub throttle: f64,
    pub sas: SasMode,
    pub next_stage: i32,
    pub stages: Vec<StageDv>,
    pub dv_total_vac: f64,
    pub dv_total_here: f64,
    pub local_g: f64,
    pub control_authority: DVec3,

    pub max_q: f64,
    pub max_g: f64,
    pub max_mach: f64,
    pub max_heat_flux: f64,
    pub max_altitude: f64,

    pub physics_steps: usize,
    pub rails_evals: u64,
}

pub fn telemetry(sim: &Simulation) -> Telemetry {
    let v = &sim.vessel;
    let b = v.ref_body;
    let body = &sim.system.bodies[b];
    let (lat, lon, alt) = sim.system.lat_lon_alt(b, v.r, sim.time);
    let (east, north, up) = sim.system.enu(b, v.r);
    let w = sim.system.angular_velocity(b);
    let v_srf = v.v - w.cross(v.r);
    let vs = v_srf.dot(up);
    let hs = (v_srf - up * vs).length();
    let nose = v.nose();
    let pitch = nose.dot(up).clamp(-1.0, 1.0).asin();
    let heading = wrap_tau(nose.dot(east).atan2(nose.dot(north)));
    // Orbital elements are shown relative to the body's equator, as pilots expect.
    let eq = DQuat::from_rotation_x(body.axial_tilt).inverse();
    let orbit = orbit_from_state(eq * v.r, eq * v.v, body.gm);
    let mp = v.mass_props();
    let local_g = body.gm / v.r.length_squared();
    let d = &sim.diag;
    let stages = if v.parts.is_empty() {
        Vec::new()
    } else {
        v.delta_v(
            d.atmo.pressure,
            body.atmosphere
                .as_ref()
                .map_or(101_325.0, |a| a.surface_pressure()),
            local_g,
        )
    };
    let lead = v
        .parts
        .get(d.lead_part.min(v.parts.len().saturating_sub(1)));

    let situation = if v.destroyed.is_some() {
        "DESTROYED"
    } else if v.landed.is_some() {
        "LANDED"
    } else if alt < body.atmosphere_top().min(140_000.0) && d.atmo.density > 1e-9 {
        "FLYING"
    } else if orbit.ecc >= 1.0 || orbit.apoapsis > body.soi {
        "ESCAPING"
    } else if orbit.periapsis - body.radius
        < body.atmosphere.as_ref().map_or(0.0, |a| a.rails_limit())
    {
        "SUB-ORBITAL"
    } else {
        "ORBITING"
    };

    let wind_h = DVec3::new(d.wind_enu.x, d.wind_enu.y, 0.0);
    let wind_from = wrap_tau((-wind_h.x).atan2(-wind_h.y)).to_degrees();
    let mut ablator = 0.0;
    let mut ablator_max = 0.0;
    for p in &v.parts {
        ablator += p.ablator;
        ablator_max += p.def.thermal.ablator_mass;
    }

    Telemetry {
        time: sim.time,
        met: sim.time - sim.start_time,
        warp: sim.warp(),
        on_rails: sim.warp_index > PHYSICS_WARP_MAX,
        body: body.name.clone(),
        situation,
        destroyed: v.destroyed.clone(),
        altitude: alt,
        latitude: lat.to_degrees(),
        longitude: lon.to_degrees(),
        vertical_speed: vs,
        surface_speed: v_srf.length(),
        horizontal_speed: hs,
        orbital_speed: v.v.length(),
        pitch: pitch.to_degrees(),
        heading: heading.to_degrees(),
        angular_rate: v.omega.length().to_degrees(),
        mach: d.aero.mach,
        dynamic_pressure: d.aero.dynamic_pressure,
        aoa: d.aero.aoa.to_degrees(),
        g_load: d.proper_accel.length() / G0,
        drag: d.aero.drag,
        static_margin: d.aero.cop_y.map(|c| {
            let cal = 2.0 * v.parts.iter().map(|p| p.max_radius()).fold(0.1, f64::max);
            (mp.com_y - c) / cal
        }),
        heat_flux: d.heat_flux,
        lead_part: lead.map(|p| p.def.name.clone()).unwrap_or_default(),
        lead_temp: lead.map_or(0.0, |p| p.temperature),
        lead_max_temp: lead.map_or(0.0, |p| p.def.thermal.max_temp),
        ablator,
        ablator_max,
        pressure: d.atmo.pressure,
        density: d.atmo.density,
        temperature: d.atmo.temperature,
        speed_of_sound: d.atmo.speed_of_sound,
        wind_speed: wind_h.length(),
        wind_from,
        apoapsis_alt: orbit.apoapsis - body.radius,
        periapsis_alt: orbit.periapsis - body.radius,
        orbit,
        soi: body.soi,
        mass: mp.mass,
        propellant: v.parts.iter().map(|p| p.propellant).sum(),
        thrust: d.thrust,
        twr: d.thrust / (mp.mass * local_g),
        throttle: sim.controls.throttle,
        sas: sim.controls.sas,
        next_stage: v.next_stage,
        dv_total_vac: stages.iter().map(|s| s.dv_vac).sum(),
        dv_total_here: stages.iter().map(|s| s.dv_here).sum(),
        stages,
        local_g,
        control_authority: d.control_authority,
        max_q: sim.stats.max_q,
        max_g: sim.stats.max_g,
        max_mach: sim.stats.max_mach,
        max_heat_flux: sim.stats.max_heat_flux,
        max_altitude: sim.stats.max_altitude,
        physics_steps: sim.perf.physics_steps,
        rails_evals: sim.perf.rails_evals,
    }
}
