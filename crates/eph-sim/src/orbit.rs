//! Two-body (Keplerian) orbital mechanics: propagating elements, converting state vectors
//! to orbital parameters, and sampling conics for drawing.

use crate::math::*;
use std::f64::consts::{PI, TAU};

/// Classical orbital elements. Angles in radians, `m0` is the mean anomaly at `epoch`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elements {
    pub a: f64,
    pub e: f64,
    pub i: f64,
    pub lan: f64,
    pub argp: f64,
    pub m0: f64,
    pub epoch: f64,
}

/// Solve Kepler's equation `M = E - e sin E` for the eccentric anomaly (elliptic orbits).
pub fn solve_kepler(m: f64, e: f64) -> f64 {
    let m = wrap_pi(m);
    let mut ea = if e < 0.8 { m } else { PI.copysign(m) };
    for _ in 0..50 {
        let f = ea - e * ea.sin() - m;
        let fp = 1.0 - e * ea.cos();
        let d = f / fp;
        ea -= d;
        if d.abs() < 1e-14 {
            break;
        }
    }
    ea
}

impl Elements {
    /// Perifocal basis (P towards periapsis, Q 90° ahead in the orbit plane, W orbit normal).
    pub fn basis(&self) -> (DVec3, DVec3, DVec3) {
        let rot = DQuat::from_rotation_z(self.lan)
            * DQuat::from_rotation_x(self.i)
            * DQuat::from_rotation_z(self.argp);
        (rot * DVec3::X, rot * DVec3::Y, rot * DVec3::Z)
    }

    pub fn mean_motion(&self, mu: f64) -> f64 {
        (mu / (self.a * self.a * self.a)).sqrt()
    }

    pub fn period(&self, mu: f64) -> f64 {
        TAU / self.mean_motion(mu)
    }

    /// Position and velocity relative to the focus at time `t` (elliptic orbits only).
    pub fn state_at(&self, mu: f64, t: f64) -> (DVec3, DVec3) {
        let n = self.mean_motion(mu);
        let m = self.m0 + n * (t - self.epoch);
        let ea = solve_kepler(m, self.e);
        let (s, c) = ea.sin_cos();
        let fac = (1.0 - self.e * self.e).sqrt();
        let x = self.a * (c - self.e);
        let y = self.a * fac * s;
        let denom = 1.0 - self.e * c;
        let vx = -n * self.a * s / denom;
        let vy = n * self.a * fac * c / denom;
        let (p, q, _) = self.basis();
        (p * x + q * y, p * vx + q * vy)
    }
}

/// Everything a pilot wants to know about the current osculating orbit.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrbitInfo {
    pub mu: f64,
    /// Semi-major axis (negative for hyperbolic orbits).
    pub sma: f64,
    pub ecc: f64,
    pub inc: f64,
    pub lan: f64,
    pub argp: f64,
    pub true_anomaly: f64,
    /// Periapsis *radius* (from the body centre).
    pub periapsis: f64,
    /// Apoapsis radius; `INFINITY` when unbound.
    pub apoapsis: f64,
    /// Orbital period; `INFINITY` when unbound.
    pub period: f64,
    /// Time until next periapsis; `NAN` if it has already been passed on an escape trajectory.
    pub time_to_periapsis: f64,
    /// Time until next apoapsis; `INFINITY` when unbound.
    pub time_to_apoapsis: f64,
    pub energy: f64,
    pub e_vec: DVec3,
    pub h_vec: DVec3,
}

pub fn orbit_from_state(r: DVec3, v: DVec3, mu: f64) -> OrbitInfo {
    let rmag = r.length();
    let v2 = v.length_squared();
    let h = r.cross(v);
    let hmag = h.length().max(1e-30);
    let e_vec = ((v2 - mu / rmag) * r - r.dot(v) * v) / mu;
    let e = e_vec.length();
    let energy = v2 / 2.0 - mu / rmag;
    let sma = if energy.abs() > 1e-12 {
        -mu / (2.0 * energy)
    } else {
        f64::INFINITY
    };
    let p = hmag * hmag / mu;
    let periapsis = p / (1.0 + e);
    let apoapsis = if e < 1.0 {
        p / (1.0 - e)
    } else {
        f64::INFINITY
    };
    let inc = (h.z / hmag).clamp(-1.0, 1.0).acos();
    let node = DVec3::Z.cross(h);
    let nmag = node.length();
    let lan = if nmag > 1e-9 * hmag {
        let l = (node.x / nmag).clamp(-1.0, 1.0).acos();
        if node.y < 0.0 { TAU - l } else { l }
    } else {
        0.0
    };
    let argp = if e > 1e-9 {
        if nmag > 1e-9 * hmag {
            let w = (node.dot(e_vec) / (nmag * e)).clamp(-1.0, 1.0).acos();
            if e_vec.z < 0.0 { TAU - w } else { w }
        } else {
            wrap_tau(e_vec.y.atan2(e_vec.x))
        }
    } else {
        0.0
    };
    let true_anomaly = if e > 1e-9 {
        let nu = (e_vec.dot(r) / (e * rmag)).clamp(-1.0, 1.0).acos();
        if r.dot(v) < 0.0 { TAU - nu } else { nu }
    } else {
        0.0
    };

    let (period, time_to_periapsis, time_to_apoapsis) = if e < 1.0 {
        let n = (mu / (sma * sma * sma)).sqrt();
        let period = TAU / n;
        if e > 1e-9 {
            let ea = 2.0 * (((1.0 - e) / (1.0 + e)).sqrt() * (true_anomaly / 2.0).tan()).atan();
            let m = wrap_tau(ea - e * ea.sin());
            let tpe = (TAU - m).rem_euclid(TAU) / n;
            let tap = (PI - m).rem_euclid(TAU) / n;
            (period, tpe, tap)
        } else {
            (period, 0.0, period / 2.0)
        }
    } else {
        let nu = wrap_pi(true_anomaly);
        let f = 2.0 * (((e - 1.0) / (e + 1.0)).sqrt() * (nu / 2.0).tan()).atanh();
        let m = e * f.sinh() - f;
        let n = (mu / (-sma).powi(3)).sqrt();
        let tpe = if m < 0.0 { -m / n } else { f64::NAN };
        (f64::INFINITY, tpe, f64::INFINITY)
    };

    OrbitInfo {
        mu,
        sma,
        ecc: e,
        inc,
        lan,
        argp,
        true_anomaly,
        periapsis,
        apoapsis,
        period,
        time_to_periapsis,
        time_to_apoapsis,
        energy,
        e_vec,
        h_vec: h,
    }
}

/// Sample the osculating conic through `r` as a polyline (relative to the focus), clipped to
/// `max_radius` (normally the sphere of influence). Closed ellipses repeat the first point.
pub fn conic_points(r: DVec3, v: DVec3, mu: f64, max_radius: f64, n: usize) -> Vec<DVec3> {
    let info = orbit_from_state(r, v, mu);
    let h = info.h_vec;
    if h.length() < 1e-6 {
        return Vec::new();
    }
    let e = info.ecc;
    let pdir = if e > 1e-9 {
        info.e_vec / e
    } else {
        r.normalize()
    };
    let wdir = h.normalize();
    let qdir = wdir.cross(pdir);
    let p = h.length_squared() / mu;

    let mut nu_lim = PI;
    if e >= 1.0 {
        nu_lim = (-1.0 / e).acos() * 0.999;
    }
    if info.apoapsis > max_radius && e > 1e-9 {
        let c = ((p / max_radius - 1.0) / e).clamp(-1.0, 1.0);
        nu_lim = nu_lim.min(c.acos());
    }
    let n = n.max(8);
    let mut pts = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let nu = -nu_lim + 2.0 * nu_lim * (k as f64) / (n as f64);
        let rr = p / (1.0 + e * nu.cos());
        pts.push((pdir * nu.cos() + qdir * nu.sin()) * rr);
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    const MU_EARTH: f64 = 3.986_004_418e14;

    #[test]
    fn kepler_round_trip() {
        let el = Elements {
            a: 7.2e6,
            e: 0.13,
            i: 0.9,
            lan: 1.1,
            argp: 2.3,
            m0: 0.7,
            epoch: 0.0,
        };
        for &t in &[0.0, 500.0, 3333.0, 12000.0] {
            let (r, v) = el.state_at(MU_EARTH, t);
            let info = orbit_from_state(r, v, MU_EARTH);
            assert!((info.sma - el.a).abs() < 1e-3, "sma {}", info.sma);
            assert!((info.ecc - el.e).abs() < 1e-10);
            assert!((info.inc - el.i).abs() < 1e-10);
            assert!((info.lan - el.lan).abs() < 1e-10);
            assert!((info.argp - el.argp).abs() < 1e-9);
        }
    }

    #[test]
    fn time_to_apsides_are_consistent() {
        let el = Elements {
            a: 8.0e6,
            e: 0.2,
            i: 0.1,
            lan: 0.0,
            argp: 0.0,
            m0: 1.0,
            epoch: 0.0,
        };
        let (r, v) = el.state_at(MU_EARTH, 0.0);
        let info = orbit_from_state(r, v, MU_EARTH);
        // Propagating by time_to_periapsis must land on periapsis.
        let (r2, _) = el.state_at(MU_EARTH, info.time_to_periapsis);
        assert!((r2.length() - info.periapsis).abs() < 1.0);
        let (r3, _) = el.state_at(MU_EARTH, info.time_to_apoapsis);
        assert!((r3.length() - info.apoapsis).abs() < 1.0);
    }

    #[test]
    fn hyperbolic_orbit_detected() {
        let r = DVec3::new(7.0e6, 0.0, 0.0);
        let v = DVec3::new(0.0, 12_000.0, 0.0);
        let info = orbit_from_state(r, v, MU_EARTH);
        assert!(info.ecc > 1.0);
        assert!(info.apoapsis.is_infinite());
        assert!(info.sma < 0.0);
    }
}
