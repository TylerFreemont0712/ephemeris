//! Numerical integrators for the translational state `(r, v)`.
//!
//! * [`rk4_step`] — fixed step, used in full-physics mode where forces change every tick.
//! * [`Dopri5`] — adaptive Dormand–Prince 5(4), used "on rails" during high time warp: it takes
//!   big steps where the orbit is gentle and small ones near periapsis, so warping a long
//!   transfer costs only a handful of force evaluations per frame.

use crate::math::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub r: DVec3,
    pub v: DVec3,
}

/// One classical RK4 step of `r'' = accel(t, r, v)`.
pub fn rk4_step(
    s: State,
    t: f64,
    h: f64,
    accel: &mut impl FnMut(f64, DVec3, DVec3) -> DVec3,
) -> State {
    let k1v = accel(t, s.r, s.v);
    let k1r = s.v;
    let k2v = accel(t + h / 2.0, s.r + k1r * h / 2.0, s.v + k1v * h / 2.0);
    let k2r = s.v + k1v * h / 2.0;
    let k3v = accel(t + h / 2.0, s.r + k2r * h / 2.0, s.v + k2v * h / 2.0);
    let k3r = s.v + k2v * h / 2.0;
    let k4v = accel(t + h, s.r + k3r * h, s.v + k3v * h);
    let k4r = s.v + k3v * h;
    State {
        r: s.r + (k1r + 2.0 * k2r + 2.0 * k3r + k4r) * h / 6.0,
        v: s.v + (k1v + 2.0 * k2v + 2.0 * k3v + k4v) * h / 6.0,
    }
}

/// Adaptive Dormand–Prince 5(4) integrator with a persistent step-size hint.
#[derive(Clone, Debug)]
pub struct Dopri5 {
    pub rtol: f64,
    pub atol_r: f64,
    pub atol_v: f64,
    /// Last successful step size, reused as the first guess next time.
    pub h: f64,
    pub min_h: f64,
    pub max_h: f64,
    /// Total force evaluations — handy for profiling.
    pub evaluations: u64,
}

impl Default for Dopri5 {
    fn default() -> Self {
        Dopri5 {
            rtol: 1e-11,
            atol_r: 1e-3,
            atol_v: 1e-6,
            h: 10.0,
            min_h: 1e-3,
            max_h: 86_400.0,
            evaluations: 0,
        }
    }
}

const C: [f64; 7] = [0.0, 1.0 / 5.0, 3.0 / 10.0, 4.0 / 5.0, 8.0 / 9.0, 1.0, 1.0];
const A: [[f64; 6]; 7] = [
    [0.0; 6],
    [1.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0],
    [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0, 0.0, 0.0, 0.0],
    [
        19372.0 / 6561.0,
        -25360.0 / 2187.0,
        64448.0 / 6561.0,
        -212.0 / 729.0,
        0.0,
        0.0,
    ],
    [
        9017.0 / 3168.0,
        -355.0 / 33.0,
        46732.0 / 5247.0,
        49.0 / 176.0,
        -5103.0 / 18656.0,
        0.0,
    ],
    [
        35.0 / 384.0,
        0.0,
        500.0 / 1113.0,
        125.0 / 192.0,
        -2187.0 / 6784.0,
        11.0 / 84.0,
    ],
];
const B: [f64; 7] = [
    35.0 / 384.0,
    0.0,
    500.0 / 1113.0,
    125.0 / 192.0,
    -2187.0 / 6784.0,
    11.0 / 84.0,
    0.0,
];
const E: [f64; 7] = [
    71.0 / 57600.0,
    0.0,
    -71.0 / 16695.0,
    71.0 / 1920.0,
    -17253.0 / 339200.0,
    22.0 / 525.0,
    -1.0 / 40.0,
];

impl Dopri5 {
    /// Integrate from `t0` to `t1` exactly, adapting internal steps. Returns the new state.
    pub fn propagate(
        &mut self,
        mut s: State,
        t0: f64,
        t1: f64,
        accel: &mut impl FnMut(f64, DVec3, DVec3) -> DVec3,
    ) -> State {
        let mut t = t0;
        let mut guard = 0;
        while t < t1 && guard < 100_000 {
            guard += 1;
            let h = self.h.clamp(self.min_h, self.max_h).min(t1 - t);
            let (next, err) = self.try_step(s, t, h, accel);
            if err <= 1.0 || h <= self.min_h {
                s = next;
                t += h;
                let factor = if err == 0.0 {
                    5.0
                } else {
                    (0.9 * err.powf(-0.2)).clamp(0.2, 5.0)
                };
                // Don't let a short final step shrink the hint.
                if h >= self.h * 0.999 || factor < 1.0 {
                    self.h = h * factor;
                }
            } else {
                self.h = h * (0.9 * err.powf(-0.2)).clamp(0.1, 1.0);
            }
        }
        s
    }

    fn try_step(
        &mut self,
        s: State,
        t: f64,
        h: f64,
        accel: &mut impl FnMut(f64, DVec3, DVec3) -> DVec3,
    ) -> (State, f64) {
        let mut kr = [DVec3::ZERO; 7];
        let mut kv = [DVec3::ZERO; 7];
        for i in 0..7 {
            let mut r = s.r;
            let mut v = s.v;
            for j in 0..i {
                r += kr[j] * (A[i][j] * h);
                v += kv[j] * (A[i][j] * h);
            }
            kr[i] = v;
            kv[i] = accel(t + C[i] * h, r, v);
            self.evaluations += 1;
        }
        let mut r = s.r;
        let mut v = s.v;
        let mut er = DVec3::ZERO;
        let mut ev = DVec3::ZERO;
        for i in 0..7 {
            r += kr[i] * (B[i] * h);
            v += kv[i] * (B[i] * h);
            er += kr[i] * (E[i] * h);
            ev += kv[i] * (E[i] * h);
        }
        let sr = self.atol_r + self.rtol * s.r.abs().max(r.abs());
        let sv = self.atol_v + self.rtol * s.v.abs().max(v.abs());
        let q = (er / sr).length_squared() + (ev / sv).length_squared();
        let err = (q / 6.0).sqrt();
        (State { r, v }, err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MU: f64 = 3.986_004_418e14;

    fn energy(s: State) -> f64 {
        s.v.length_squared() / 2.0 - MU / s.r.length()
    }

    fn kepler(_t: f64, r: DVec3, _v: DVec3) -> DVec3 {
        -MU * r / r.length().powi(3)
    }

    #[test]
    fn dopri_conserves_energy_over_many_orbits() {
        let r0 = 7.0e6;
        let s0 = State {
            r: DVec3::new(r0, 0.0, 0.0),
            v: DVec3::new(0.0, (MU / r0).sqrt() * 1.1, 0.0),
        };
        let mut d = Dopri5::default();
        let s1 = d.propagate(s0, 0.0, 10.0 * 86_400.0, &mut kepler);
        let rel = ((energy(s1) - energy(s0)) / energy(s0)).abs();
        assert!(rel < 1e-7, "energy drift {rel}");
        // A ten-day propagation should need far fewer evaluations than a fixed 1 s step.
        assert!(d.evaluations < 200_000, "evals {}", d.evaluations);
    }

    #[test]
    fn rk4_circular_orbit_returns_home() {
        let r0 = 6.771e6;
        let vc = (MU / r0).sqrt();
        let period = std::f64::consts::TAU * (r0.powi(3) / MU).sqrt();
        let mut s = State {
            r: DVec3::new(r0, 0.0, 0.0),
            v: DVec3::new(0.0, vc, 0.0),
        };
        let n = (period / 0.05).round() as usize;
        let h = period / n as f64;
        for k in 0..n {
            s = rk4_step(s, k as f64 * h, h, &mut kepler);
        }
        assert!(
            (s.r - DVec3::new(r0, 0.0, 0.0)).length() < 1.0,
            "miss {}",
            (s.r - DVec3::new(r0, 0.0, 0.0)).length()
        );
    }
}
