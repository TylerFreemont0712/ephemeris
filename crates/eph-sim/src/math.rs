//! Constants and small numeric helpers.

pub use glam::{DMat3, DQuat, DVec3};

/// Standard gravity, used for Isp conversions (m/s²).
pub const G0: f64 = 9.806_65;
/// Astronomical unit (m).
pub const AU: f64 = 1.495_978_707e11;
/// Stefan–Boltzmann constant (W/m²/K⁴).
pub const SIGMA: f64 = 5.670_374_419e-8;
/// Universal gas constant (J/mol/K).
pub const R_GAS: f64 = 8.314_462_618;

/// Wrap an angle to `[0, 2π)`.
pub fn wrap_tau(x: f64) -> f64 {
    x.rem_euclid(std::f64::consts::TAU)
}

/// Wrap an angle to `[-π, π)`.
pub fn wrap_pi(x: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    (x + PI).rem_euclid(TAU) - PI
}

/// Piecewise-linear lookup in a table sorted by `x`, clamped at both ends.
pub fn lerp_table(table: &[(f64, f64)], x: f64) -> f64 {
    debug_assert!(!table.is_empty());
    if x <= table[0].0 {
        return table[0].1;
    }
    for w in table.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x <= x1 {
            let f = (x - x0) / (x1 - x0);
            return y0 + (y1 - y0) * f;
        }
    }
    table[table.len() - 1].1
}

/// Piecewise log-linear lookup (for quantities like density that fall off exponentially).
/// Values must be positive. Clamped at the low end, `None` above the table.
pub fn log_lerp_table(table: &[(f64, f64)], x: f64) -> Option<f64> {
    if x <= table[0].0 {
        return Some(table[0].1);
    }
    for w in table.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x <= x1 {
            let f = (x - x0) / (x1 - x0);
            return Some((y0.ln() + (y1.ln() - y0.ln()) * f).exp());
        }
    }
    None
}

/// Rotation that takes the vessel nose (`+Y`) onto `dir`, as a body-frame rotation vector
/// (axis × angle) — used by the attitude controller. `att` maps body → inertial.
pub fn nose_error(att: DQuat, dir_inertial: DVec3) -> DVec3 {
    let target_body = att.inverse() * dir_inertial.normalize_or_zero();
    if target_body == DVec3::ZERO {
        return DVec3::ZERO;
    }
    let axis = DVec3::Y.cross(target_body);
    let s = axis.length();
    let c = DVec3::Y.dot(target_body);
    let angle = s.atan2(c);
    if s < 1e-12 {
        if c > 0.0 {
            DVec3::ZERO
        } else {
            DVec3::X * std::f64::consts::PI
        }
    } else {
        axis / s * angle
    }
}

/// Smallest rotation vector (body frame) from `att` to `target`.
pub fn attitude_error(att: DQuat, target: DQuat) -> DVec3 {
    let mut dq = att.inverse() * target;
    if dq.w < 0.0 {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    if angle.abs() < 1e-12 {
        DVec3::ZERO
    } else {
        axis * angle
    }
}
