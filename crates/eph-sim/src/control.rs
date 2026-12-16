//! Pilot inputs and the attitude controller (SAS).

use crate::math::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SasMode {
    #[default]
    Off,
    /// Hold the attitude the vessel had when the stick was released.
    Hold,
    Prograde,
    Retrograde,
    RadialOut,
    RadialIn,
    Normal,
    AntiNormal,
    /// Prograde relative to the air (useful in the atmosphere).
    SurfacePrograde,
    SurfaceRetrograde,
}

impl SasMode {
    pub fn label(self) -> &'static str {
        match self {
            SasMode::Off => "OFF",
            SasMode::Hold => "HOLD",
            SasMode::Prograde => "PROGRADE",
            SasMode::Retrograde => "RETROGRADE",
            SasMode::RadialOut => "RADIAL OUT",
            SasMode::RadialIn => "RADIAL IN",
            SasMode::Normal => "NORMAL",
            SasMode::AntiNormal => "ANTI-NORMAL",
            SasMode::SurfacePrograde => "SRF PROGRADE",
            SasMode::SurfaceRetrograde => "SRF RETROGRADE",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    /// 0..1
    pub throttle: f64,
    /// -1..1 each: pitch (about body X), yaw (about body Z), roll (about body Y).
    pub pitch: f64,
    pub yaw: f64,
    pub roll: f64,
    pub sas: SasMode,
}

impl Controls {
    pub fn has_rotation_input(&self) -> bool {
        self.pitch != 0.0 || self.yaw != 0.0 || self.roll != 0.0
    }

    /// Pilot torque request in body axes, normalised (-1..1).
    pub fn rotation_vector(&self) -> DVec3 {
        DVec3::new(self.pitch, self.roll, -self.yaw)
    }
}

/// Rate-limited PD attitude controller.
///
/// `error` is the rotation vector (body frame) still to go, `max_torque` the authority per
/// axis, `inertia` the principal moments. Commands an angular rate that lets the vessel stop
/// on target with half its authority, then servos the rate.
pub fn sas_torque(
    error: DVec3,
    omega: DVec3,
    max_torque: DVec3,
    inertia: DVec3,
    roll_free: bool,
) -> DVec3 {
    let mut out = DVec3::ZERO;
    for i in 0..3 {
        let tmax = max_torque[i];
        let iner = inertia[i].max(1e-6);
        if tmax <= 0.0 {
            continue;
        }
        let err = if roll_free && i == 1 { 0.0 } else { error[i] };
        let alpha = 0.5 * tmax / iner;
        let w_cmd = err.signum()
            * (2.0 * alpha * err.abs()).sqrt().min(0.5)
            * if err.abs() < 1e-4 {
                err.abs() / 1e-4
            } else {
                1.0
            };
        let tau = iner * (w_cmd - omega[i]) / 0.25;
        out[i] = tau.clamp(-tmax, tmax);
    }
    out
}
