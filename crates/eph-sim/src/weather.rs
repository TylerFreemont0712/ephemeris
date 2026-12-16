//! Weather: winds aloft and gusts.
//!
//! First version: a latitude/altitude climatology (trade winds, mid-latitude westerlies, a
//! jet stream near the tropopause) plus deterministic, smoothly varying turbulence. Wind is
//! returned in local east/north/up components and added to the co-rotating air mass, so it
//! changes airspeed, Mach, dynamic pressure and angle of attack exactly like real wind shear.
//!
//! Planned: weather systems that move (fronts, storms), surface conditions at launch sites,
//! and launch-commit criteria built on top of them.

use crate::math::*;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Weather {
    #[serde(default)]
    pub seed: u32,
    /// 0 = dead calm, 1 = a gusty day, 2+ = stormy.
    #[serde(default = "default_gust")]
    pub gustiness: f64,
    /// Peak jet-stream speed (m/s).
    #[serde(default = "default_jet")]
    pub jet_strength: f64,
}

fn default_gust() -> f64 {
    0.6
}
fn default_jet() -> f64 {
    35.0
}

impl Default for Weather {
    fn default() -> Self {
        Weather {
            seed: 1,
            gustiness: default_gust(),
            jet_strength: default_jet(),
        }
    }
}

fn hash(i: i64, seed: u32) -> f64 {
    let mut x = (i as u64) ^ ((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    (x as f64 / u64::MAX as f64) * 2.0 - 1.0
}

/// Smooth 1-D value noise in [-1, 1].
pub fn value_noise(x: f64, seed: u32) -> f64 {
    let i = x.floor();
    let f = x - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash(i as i64, seed);
    let b = hash(i as i64 + 1, seed);
    a + (b - a) * s
}

fn fbm(x: f64, seed: u32) -> f64 {
    0.6 * value_noise(x, seed)
        + 0.3 * value_noise(x * 2.7, seed ^ 0x55)
        + 0.1 * value_noise(x * 7.1, seed ^ 0xAA)
}

impl Weather {
    /// Wind (east, north, up) in m/s at latitude/longitude (rad), altitude (m), time (s).
    pub fn wind_enu(&self, lat: f64, lon: f64, alt: f64, t: f64) -> DVec3 {
        if alt > 100_000.0 {
            return DVec3::ZERO;
        }
        let deg = lat.to_degrees();
        // Surface: easterly trades at the equator, westerlies around 50-60°.
        let surface = -6.0 * (3.0 * lat).cos();
        // Jet stream centred near ±35° latitude.
        let jet = self.jet_strength * (-((deg.abs() - 35.0) / 12.0).powi(2)).exp() + 5.0;
        let zonal = if alt < 11_000.0 {
            let f = (alt.max(0.0) / 11_000.0).powf(0.8);
            surface + (jet - surface) * f
        } else if alt < 20_000.0 {
            jet + (0.2 * jet - jet) * ((alt - 11_000.0) / 9_000.0)
        } else if alt < 80_000.0 {
            0.2 * jet
        } else {
            0.2 * jet * (1.0 - (alt - 80_000.0) / 20_000.0)
        };

        // Turbulence: strongest in the boundary layer, some clear-air turbulence near the jet.
        let boundary = (-alt.max(0.0) / 1_500.0).exp();
        let cat = (-((alt - 11_000.0) / 3_000.0).powi(2)).exp() * 0.5;
        let amp = self.gustiness * 7.0 * (boundary + cat + 0.05);
        let x = t / 6.0 + lon * 40.0 + alt / 900.0;
        let gust = DVec3::new(
            fbm(x, self.seed),
            fbm(x + 17.3, self.seed.wrapping_add(1)),
            0.3 * fbm(x + 41.9, self.seed.wrapping_add(2)),
        ) * amp;

        DVec3::new(zonal, 0.0, 0.0) + gust
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jet_stream_is_strongest_near_tropopause() {
        let w = Weather {
            gustiness: 0.0,
            ..Default::default()
        };
        let lat = 35f64.to_radians();
        let surf = w.wind_enu(lat, 0.0, 0.0, 0.0).x;
        let jet = w.wind_enu(lat, 0.0, 11_000.0, 0.0).x;
        let strat = w.wind_enu(lat, 0.0, 40_000.0, 0.0).x;
        assert!(jet > surf && jet > strat);
    }

    #[test]
    fn noise_is_continuous() {
        let a = value_noise(3.999_999, 7);
        let b = value_noise(4.000_001, 7);
        assert!((a - b).abs() < 1e-4);
    }
}
