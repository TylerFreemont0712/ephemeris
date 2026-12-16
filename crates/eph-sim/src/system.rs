//! The solar system: celestial bodies on Keplerian rails, their rotation, and spheres of
//! influence.

use crate::atmosphere::Atmosphere;
use crate::math::*;
use crate::orbit::Elements;
use std::f64::consts::TAU;

#[derive(Clone, Debug)]
pub struct Body {
    pub name: String,
    pub parent: Option<usize>,
    /// Gravitational parameter GM (m³/s²).
    pub gm: f64,
    /// Mean radius (m) — the reference surface for altitude.
    pub radius: f64,
    /// Oblateness coefficient J2 and its reference radius.
    pub j2: f64,
    pub j2_radius: f64,
    /// Sidereal rotation period (s); negative for retrograde, 0 for none.
    pub rotation_period: f64,
    /// Tilt of the rotation axis from the frame's +Z, about +X (rad).
    pub axial_tilt: f64,
    /// Prime meridian angle at epoch (rad).
    pub rotation_at_epoch: f64,
    pub elements: Option<Elements>,
    pub atmosphere: Option<Atmosphere>,
    /// Sphere of influence radius (m); infinite for the root.
    pub soi: f64,
    /// Rendering hints.
    pub style: String,
    pub color: [f32; 3],
}

impl Body {
    pub fn atmosphere_top(&self) -> f64 {
        self.atmosphere.as_ref().map_or(0.0, |a| a.top())
    }
}

#[derive(Clone, Debug, Default)]
pub struct SolarSystem {
    pub bodies: Vec<Body>,
}

impl SolarSystem {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.bodies
            .iter()
            .position(|b| b.name.eq_ignore_ascii_case(name))
    }

    pub fn children(&self, idx: usize) -> impl Iterator<Item = usize> + '_ {
        self.bodies
            .iter()
            .enumerate()
            .filter(move |(_, b)| b.parent == Some(idx))
            .map(|(i, _)| i)
    }

    /// Position and velocity of `idx` relative to its parent.
    pub fn local_state(&self, idx: usize, t: f64) -> (DVec3, DVec3) {
        let b = &self.bodies[idx];
        match (b.parent, &b.elements) {
            (Some(p), Some(el)) => el.state_at(self.bodies[p].gm + b.gm, t),
            _ => (DVec3::ZERO, DVec3::ZERO),
        }
    }

    /// Absolute (root-frame) position and velocity.
    pub fn state(&self, idx: usize, t: f64) -> (DVec3, DVec3) {
        let (mut r, mut v) = self.local_state(idx, t);
        let mut cur = self.bodies[idx].parent;
        while let Some(p) = cur {
            let (pr, pv) = self.local_state(p, t);
            r += pr;
            v += pv;
            cur = self.bodies[p].parent;
        }
        (r, v)
    }

    pub fn position(&self, idx: usize, t: f64) -> DVec3 {
        self.state(idx, t).0
    }

    /// Position of `idx` relative to `origin`.
    pub fn relative_state(&self, idx: usize, origin: usize, t: f64) -> (DVec3, DVec3) {
        let (a, av) = self.state(idx, t);
        let (b, bv) = self.state(origin, t);
        (a - b, av - bv)
    }

    /// Orientation of the body-fixed frame (body → inertial).
    pub fn rotation(&self, idx: usize, t: f64) -> DQuat {
        let b = &self.bodies[idx];
        let spin = if b.rotation_period != 0.0 {
            b.rotation_at_epoch + TAU * t / b.rotation_period
        } else {
            b.rotation_at_epoch
        };
        DQuat::from_rotation_x(b.axial_tilt) * DQuat::from_rotation_z(wrap_tau(spin))
    }

    /// Spin axis (inertial, unit).
    pub fn spin_axis(&self, idx: usize) -> DVec3 {
        DQuat::from_rotation_x(self.bodies[idx].axial_tilt) * DVec3::Z
    }

    /// Angular velocity vector (inertial).
    pub fn angular_velocity(&self, idx: usize) -> DVec3 {
        let b = &self.bodies[idx];
        if b.rotation_period == 0.0 {
            return DVec3::ZERO;
        }
        self.spin_axis(idx) * (TAU / b.rotation_period)
    }

    /// Point at latitude/longitude (rad) and altitude, relative to the body centre, inertial axes.
    pub fn surface_point(&self, idx: usize, lat: f64, lon: f64, alt: f64, t: f64) -> DVec3 {
        let r = self.bodies[idx].radius + alt;
        let bf = DVec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()) * r;
        self.rotation(idx, t) * bf
    }

    /// Latitude, longitude (rad) and altitude of a body-relative inertial position.
    pub fn lat_lon_alt(&self, idx: usize, r: DVec3, t: f64) -> (f64, f64, f64) {
        let bf = self.rotation(idx, t).inverse() * r;
        let len = bf.length();
        let lat = (bf.z / len).clamp(-1.0, 1.0).asin();
        let lon = bf.y.atan2(bf.x);
        (lat, lon, len - self.bodies[idx].radius)
    }

    /// Local east/north/up unit vectors (inertial) at body-relative position `r`.
    pub fn enu(&self, idx: usize, r: DVec3) -> (DVec3, DVec3, DVec3) {
        let up = r.normalize();
        let axis = self.spin_axis(idx);
        let mut east = axis.cross(up);
        if east.length_squared() < 1e-12 {
            east = DVec3::X.cross(up);
        }
        let east = east.normalize();
        let north = up.cross(east);
        (east, north, up)
    }

    /// Recompute spheres of influence (Laplace definition).
    pub fn compute_soi(&mut self) {
        for i in 0..self.bodies.len() {
            let soi = match (self.bodies[i].parent, &self.bodies[i].elements) {
                (Some(p), Some(el)) => el.a * (self.bodies[i].gm / self.bodies[p].gm).powf(0.4),
                _ => f64::INFINITY,
            };
            self.bodies[i].soi = soi;
        }
    }
}
