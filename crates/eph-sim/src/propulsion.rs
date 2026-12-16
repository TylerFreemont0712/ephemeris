//! Rocket engines: pressure-dependent specific impulse and thrust.

use crate::math::G0;
use crate::parts::EngineDef;

/// Specific impulse at ambient pressure `p` given reference surface pressure `p0`.
///
/// Linear in pressure, which is exact for a fixed nozzle: `F = F_vac − p·A_exit` with
/// constant mass flow. Vacuum-optimised engines go to (near) zero at sea level, modelling
/// flow separation.
pub fn isp_at(e: &EngineDef, p: f64, p0: f64) -> f64 {
    let f = if p0 > 0.0 { p / p0 } else { 0.0 };
    (e.isp_vac - (e.isp_vac - e.isp_sl) * f).max(0.0)
}

/// Effective throttle: anything above zero is raised to the engine's minimum.
pub fn effective_throttle(e: &EngineDef, throttle: f64) -> f64 {
    if throttle <= 0.0 {
        0.0
    } else {
        throttle.clamp(e.min_throttle, 1.0)
    }
}

/// (thrust N, mass flow kg/s) at a throttle setting and ambient pressure.
pub fn thrust(e: &EngineDef, throttle: f64, p: f64, p0: f64) -> (f64, f64) {
    let t = effective_throttle(e, throttle);
    let mdot = t * e.thrust_vac / (e.isp_vac * G0);
    (mdot * G0 * isp_at(e, p, p0), mdot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sea_level_thrust_is_lower() {
        let e = EngineDef {
            thrust_vac: 1.0e6,
            isp_vac: 311.0,
            isp_sl: 282.0,
            min_throttle: 0.4,
            gimbal_deg: 5.0,
            ignitions: 1,
            roll_control: true,
        };
        let (fv, md) = thrust(&e, 1.0, 0.0, 101_325.0);
        let (fs, md2) = thrust(&e, 1.0, 101_325.0, 101_325.0);
        assert!((fv - 1.0e6).abs() < 1e-6);
        assert_eq!(md, md2);
        assert!((fs / fv - 282.0 / 311.0).abs() < 1e-12);
        // throttle floor
        let (f_low, _) = thrust(&e, 0.1, 0.0, 101_325.0);
        assert!((f_low - 0.4e6).abs() < 1e-6);
    }
}
