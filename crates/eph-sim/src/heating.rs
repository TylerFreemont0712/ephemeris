//! Aerodynamic heating.
//!
//! Stagnation-point convective flux from the Sutton–Graves relation
//! `q = k · sqrt(ρ / r_n) · v³`, applied to the leading part's skin, balanced against
//! radiative cooling `ε σ (T⁴ − T∞⁴)`. Ablative heat shields clamp their temperature at the
//! ablation point and lose material instead. Blunt bodies (large nose radius) heat less —
//! which is exactly why capsules are blunt.

use crate::math::SIGMA;
use crate::vessel::PartInstance;
use std::f64::consts::PI;

/// Sutton–Graves constant for Earth air (SI units).
pub const SUTTON_GRAVES_K: f64 = 1.7415e-4;

/// Convective stagnation heat flux (W/m²).
pub fn stagnation_flux(rho: f64, speed: f64, nose_radius: f64) -> f64 {
    if rho <= 0.0 {
        return 0.0;
    }
    SUTTON_GRAVES_K * (rho / nose_radius.max(0.05)).sqrt() * speed.powi(3)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HeatResult {
    pub flux: f64,
    pub ablated: f64,
    pub failed: bool,
}

/// Advance the skin temperature of `part`. `leading` parts take the convective flux.
pub fn update_part(
    part: &mut PartInstance,
    flux: f64,
    ambient_t: f64,
    dt: f64,
    leading: bool,
) -> HeatResult {
    let th = &part.def.thermal;
    let r = part.max_radius().max(0.1);
    let area = PI * r * r;
    let heat_in = if leading { flux * area } else { 0.0 };
    let t = part.temperature;
    let ta = ambient_t.max(3.0);
    let heat_out = th.emissivity * SIGMA * (t.powi(4) - ta.powi(4)) * area;
    let cap = part.skin_mass() * th.heat_capacity;
    let mut new_t = t + (heat_in - heat_out) * dt / cap.max(1.0);
    let mut ablated = 0.0;
    if part.ablator > 0.0 && new_t > th.ablation_temp {
        let excess = (new_t - th.ablation_temp) * cap;
        ablated = (excess / th.ablation_heat).min(part.ablator);
        part.ablator -= ablated;
        new_t = th.ablation_temp + (excess - ablated * th.ablation_heat) / cap;
    }
    part.temperature = new_t.max(3.0);
    HeatResult {
        flux: if leading { flux } else { 0.0 },
        ablated,
        failed: part.temperature > th.max_temp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blunt_bodies_heat_less() {
        let sharp = stagnation_flux(1e-4, 7_500.0, 0.1);
        let blunt = stagnation_flux(1e-4, 7_500.0, 2.0);
        assert!(blunt < sharp / 4.0);
        // LEO-entry order of magnitude: hundreds of kW/m² for a blunt capsule.
        assert!(blunt > 1e5 && blunt < 5e6, "{blunt}");
    }
}
