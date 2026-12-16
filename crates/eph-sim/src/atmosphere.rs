//! Atmosphere models.
//!
//! Earth uses the U.S. Standard Atmosphere 1976 below 86 km and its tabulated density above
//! (log-interpolated up to 1000 km). Other bodies use an isothermal exponential model until
//! they get their own tables.

use crate::math::*;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AtmoState {
    pub pressure: f64,
    pub density: f64,
    pub temperature: f64,
    pub speed_of_sound: f64,
}

impl AtmoState {
    pub const VACUUM: AtmoState = AtmoState {
        pressure: 0.0,
        density: 0.0,
        temperature: 3.0,
        speed_of_sound: 0.0,
    };
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "model", rename_all = "snake_case")]
pub enum Atmosphere {
    /// U.S. Standard Atmosphere 1976 (Earth).
    Us1976,
    /// Isothermal exponential atmosphere.
    Exponential {
        surface_pressure: f64,
        scale_height: f64,
        temperature: f64,
        /// kg/mol
        molar_mass: f64,
        #[serde(default = "default_gamma")]
        gamma: f64,
        /// Altitude above which density is treated as zero.
        top: f64,
    },
}

fn default_gamma() -> f64 {
    1.4
}

const M_AIR: f64 = 0.028_964_4;
const GAMMA_AIR: f64 = 1.4;
const R0_EARTH: f64 = 6_356_766.0;

/// (geopotential base height m, base temperature K, lapse rate K/m, base pressure Pa)
const US76_LAYERS: [(f64, f64, f64, f64); 7] = [
    (0.0, 288.15, -0.0065, 101_325.0),
    (11_000.0, 216.65, 0.0, 22_632.06),
    (20_000.0, 216.65, 0.001, 5_474.889),
    (32_000.0, 228.65, 0.0028, 868.018_7),
    (47_000.0, 270.65, 0.0, 110.906_3),
    (51_000.0, 270.65, -0.0028, 66.938_87),
    (71_000.0, 214.65, -0.002, 3.956_420),
];

/// Upper atmosphere density (geometric altitude m, kg/m³) — USSA-76 tabulated values.
const US76_UPPER_DENSITY: [(f64, f64); 20] = [
    (86_000.0, 6.958e-6),
    (100_000.0, 5.604e-7),
    (110_000.0, 9.708e-8),
    (120_000.0, 2.222e-8),
    (130_000.0, 8.152e-9),
    (140_000.0, 3.831e-9),
    (150_000.0, 2.076e-9),
    (180_000.0, 5.194e-10),
    (200_000.0, 2.541e-10),
    (250_000.0, 6.073e-11),
    (300_000.0, 1.916e-11),
    (350_000.0, 7.014e-12),
    (400_000.0, 2.803e-12),
    (450_000.0, 1.184e-12),
    (500_000.0, 5.215e-13),
    (600_000.0, 1.137e-13),
    (700_000.0, 3.070e-14),
    (800_000.0, 1.136e-14),
    (900_000.0, 5.759e-15),
    (1_000_000.0, 3.561e-15),
];

/// Upper atmosphere kinetic temperature (geometric altitude m, K).
const US76_UPPER_TEMP: [(f64, f64); 7] = [
    (86_000.0, 186.87),
    (100_000.0, 195.08),
    (120_000.0, 360.0),
    (150_000.0, 634.39),
    (200_000.0, 854.56),
    (300_000.0, 976.01),
    (500_000.0, 999.24),
];

impl Atmosphere {
    /// Altitude above which the atmosphere is treated as absent.
    pub fn top(&self) -> f64 {
        match self {
            Atmosphere::Us1976 => 1_000_000.0,
            Atmosphere::Exponential { top, .. } => *top,
        }
    }

    /// Altitude above which drag is negligible over an orbit or two, so high time warp
    /// (which ignores drag) is allowed.
    pub fn rails_limit(&self) -> f64 {
        match self {
            Atmosphere::Us1976 => 140_000.0,
            Atmosphere::Exponential { top, .. } => *top,
        }
    }

    pub fn surface_pressure(&self) -> f64 {
        match self {
            Atmosphere::Us1976 => 101_325.0,
            Atmosphere::Exponential {
                surface_pressure, ..
            } => *surface_pressure,
        }
    }

    pub fn sample(&self, altitude: f64) -> AtmoState {
        if altitude >= self.top() {
            return AtmoState::VACUUM;
        }
        match self {
            Atmosphere::Us1976 => us1976(altitude.max(-1000.0)),
            Atmosphere::Exponential {
                surface_pressure,
                scale_height,
                temperature,
                molar_mass,
                gamma,
                ..
            } => {
                let p = surface_pressure * (-altitude.max(0.0) / scale_height).exp();
                let rho = p * molar_mass / (R_GAS * temperature);
                AtmoState {
                    pressure: p,
                    density: rho,
                    temperature: *temperature,
                    speed_of_sound: (gamma * R_GAS * temperature / molar_mass).sqrt(),
                }
            }
        }
    }
}

fn us1976(z: f64) -> AtmoState {
    if z < 86_000.0 {
        let h = R0_EARTH * z / (R0_EARTH + z);
        let mut layer = US76_LAYERS[0];
        for l in US76_LAYERS {
            if h >= l.0 {
                layer = l;
            }
        }
        let (hb, tb, lapse, pb) = layer;
        let gmr = G0 * M_AIR / R_GAS;
        let (t, p) = if lapse.abs() > 0.0 {
            let t = tb + lapse * (h - hb);
            (t, pb * (tb / t).powf(gmr / lapse))
        } else {
            (tb, pb * (-gmr * (h - hb) / tb).exp())
        };
        let rho = p * M_AIR / (R_GAS * t);
        AtmoState {
            pressure: p,
            density: rho,
            temperature: t,
            speed_of_sound: (GAMMA_AIR * R_GAS * t / M_AIR).sqrt(),
        }
    } else {
        let rho = log_lerp_table(&US76_UPPER_DENSITY, z).unwrap_or(0.0);
        let t = lerp_table(&US76_UPPER_TEMP, z);
        let p = rho * R_GAS * t / M_AIR;
        AtmoState {
            pressure: p,
            density: rho,
            temperature: t,
            speed_of_sound: (GAMMA_AIR * R_GAS * t / M_AIR).sqrt(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sea_level_matches_standard() {
        let s = Atmosphere::Us1976.sample(0.0);
        assert!((s.pressure - 101_325.0).abs() < 1e-6);
        assert!((s.density - 1.225).abs() < 1e-3);
        assert!((s.speed_of_sound - 340.29).abs() < 0.1);
    }

    #[test]
    fn tropopause_and_mesopause() {
        let s = Atmosphere::Us1976.sample(11_019.0); // geometric for 11 km geopotential
        assert!((s.temperature - 216.65).abs() < 0.1);
        let s = Atmosphere::Us1976.sample(85_999.0);
        assert!(
            (s.density - 6.958e-6).abs() / 6.958e-6 < 0.02,
            "rho {}",
            s.density
        );
    }

    #[test]
    fn density_is_monotonic() {
        let mut last = f64::INFINITY;
        let mut z = 0.0;
        while z < 999_000.0 {
            let rho = Atmosphere::Us1976.sample(z).density;
            assert!(rho < last, "density not decreasing at {z}");
            last = rho;
            z += 1_000.0;
        }
        assert_eq!(Atmosphere::Us1976.sample(1_000_001.0).density, 0.0);
    }
}
