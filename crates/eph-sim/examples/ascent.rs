//! Headless scripted ascent: proves the default rocket can reach orbit under the full
//! physics model, and doubles as a performance benchmark.
//!
//! cargo run -p eph-sim --example ascent --release

use eph_sim::autopilot::AscentGuidance;
use eph_sim::sim::PHYSICS_DT;
use eph_sim::telemetry::telemetry;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut sim = eph_sim::data::load_scenario(&data, "launch").expect("scenario");
    let mut ap = AscentGuidance::default();
    let wall = Instant::now();
    let mut steps = 0u64;
    let mut last_print = -100.0;
    while sim.time - sim.start_time < 3_000.0 && sim.vessel.destroyed.is_none() && !ap.done() {
        ap.update(&mut sim);
        let t = telemetry(&sim);
        if sim.time - last_print >= 20.0 {
            last_print = sim.time;
            println!(
                "T+{:5.0}s alt {:7.1} km  v {:5.0} m/s  Ap {:7.1} km  Pe {:8.1} km  q {:5.1} kPa  M {:4.1}  {:3.1} g  pitch {:4.1}  heat {:4.0} kW/m2  {}",
                t.met,
                t.altitude / 1e3,
                t.orbital_speed,
                t.apoapsis_alt / 1e3,
                t.periapsis_alt / 1e3,
                t.dynamic_pressure / 1e3,
                t.mach,
                t.g_load,
                t.pitch,
                t.heat_flux / 1e3,
                t.situation
            );
        }
        sim.advance(PHYSICS_DT);
        steps += 1;
    }
    let t = telemetry(&sim);
    println!("--- events ---");
    for e in &sim.events {
        println!("T+{:6.1}s  {}", e.time - sim.start_time, e.text);
    }
    println!(
        "\nresult: {}  Ap {:.1} km  Pe {:.1} km  inc {:.2} deg  remaining dv {:.0} m/s  max-Q {:.1} kPa  max-g {:.2}",
        t.situation,
        t.apoapsis_alt / 1e3,
        t.periapsis_alt / 1e3,
        t.orbit.inc.to_degrees(),
        t.dv_total_vac,
        t.max_q / 1e3,
        t.max_g
    );
    let wall = wall.elapsed().as_secs_f64();
    println!(
        "simulated {:.0} s in {:.3} s wall time ({steps} physics ticks), {:.0}x real time",
        t.met,
        wall,
        t.met / wall
    );
}
