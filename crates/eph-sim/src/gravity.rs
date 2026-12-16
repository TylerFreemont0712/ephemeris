//! Gravitational acceleration: the reference body (with J2 oblateness) plus third-body
//! perturbations from every other body on rails.

use crate::math::*;
use crate::system::SolarSystem;

/// Acceleration of a test mass at `r` (relative to `reference`, inertial axes) at time `t`.
///
/// Third bodies enter in tidal (differential) form, because the reference frame itself is
/// accelerating towards them. This is what makes Lagrange points, lunar perturbations and
/// solar tides on high Earth orbits appear naturally.
pub fn acceleration(sys: &SolarSystem, reference: usize, r: DVec3, t: f64) -> DVec3 {
    let body = &sys.bodies[reference];
    let r2 = r.length_squared();
    let rmag = r2.sqrt();
    let mut a = -body.gm * r / (r2 * rmag);

    if body.j2 != 0.0 {
        let k = sys.spin_axis(reference);
        let z = r.dot(k);
        let re = body.j2_radius;
        let f = -1.5 * body.j2 * body.gm * re * re / (r2 * r2 * rmag);
        a += f * (r * (1.0 - 5.0 * z * z / r2) + 2.0 * z * k);
    }

    let origin = sys.position(reference, t);
    for (k, other) in sys.bodies.iter().enumerate() {
        if k == reference {
            continue;
        }
        let rk = sys.position(k, t) - origin;
        let d = rk - r;
        let d3 = d.length_squared() * d.length();
        let rk3 = rk.length_squared() * rk.length();
        a += other.gm * (d / d3 - rk / rk3);
    }
    a
}
