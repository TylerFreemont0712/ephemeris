//! Procedural meshes built straight from the simulation's part geometry, so what you see is
//! exactly what the physics flies. Blender-made part models can replace these later
//! (see `.claude/skills/blender-part-pipeline`).

use crate::gfx::Vertex;
use eph_sim::parts::PartKind;
use eph_sim::vessel::Vessel;
use std::f32::consts::TAU;

#[derive(Default)]
pub struct MeshBuilder {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshBuilder {
    fn v(&mut self, pos: [f32; 3], normal: [f32; 3], color: [f32; 3]) -> u32 {
        self.verts.push(Vertex { pos, normal, color });
        (self.verts.len() - 1) as u32
    }

    #[allow(clippy::too_many_arguments)]
    /// Truncated cone along +Y from `y0` (radius `r0`) to `y1` (radius `r1`), with caps.
    pub fn frustum(
        &mut self,
        y0: f32,
        y1: f32,
        r0: f32,
        r1: f32,
        color: [f32; 3],
        seg: usize,
        caps: bool,
    ) {
        let len = (y1 - y0).max(1e-4);
        let slope = (r0 - r1) / len;
        let base = self.verts.len() as u32;
        for i in 0..=seg {
            let a = TAU * i as f32 / seg as f32;
            let (s, c) = a.sin_cos();
            let n = glam::Vec3::new(c, slope, s).normalize();
            self.v([r0 * c, y0, r0 * s], n.into(), color);
            self.v([r1 * c, y1, r1 * s], n.into(), color);
        }
        for i in 0..seg as u32 {
            let a = base + i * 2;
            self.indices
                .extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
        if caps {
            for (y, r, ny) in [(y0, r0, -1.0f32), (y1, r1, 1.0f32)] {
                if r <= 1e-3 {
                    continue;
                }
                let center = self.v([0.0, y, 0.0], [0.0, ny, 0.0], color);
                let ring = self.verts.len() as u32;
                for i in 0..=seg {
                    let a = TAU * i as f32 / seg as f32;
                    self.v([r * a.cos(), y, r * a.sin()], [0.0, ny, 0.0], color);
                }
                for i in 0..seg as u32 {
                    self.indices
                        .extend_from_slice(&[center, ring + i, ring + i + 1]);
                }
            }
        }
    }

    /// Axis-aligned box (in the given basis) centred at `c` with half extents `h`.
    pub fn cuboid(&mut self, c: glam::Vec3, h: glam::Vec3, ax: [glam::Vec3; 3], color: [f32; 3]) {
        for (axis, sign) in [
            (0, 1.0),
            (0, -1.0),
            (1, 1.0),
            (1, -1.0),
            (2, 1.0),
            (2, -1.0),
        ] {
            let n = ax[axis] * sign;
            let u = ax[(axis + 1) % 3] * h[(axis + 1) % 3];
            let w = ax[(axis + 2) % 3] * h[(axis + 2) % 3];
            let fc = c + n * h[axis];
            let b = self.verts.len() as u32;
            for (a, bb) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let p = fc + u * a + w * bb;
                self.v(p.into(), n.into(), color);
            }
            self.indices
                .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }

    /// Hemisphere dome (parachute canopy) opening downward, apex at `y`.
    pub fn dome(&mut self, y: f32, r: f32, color: [f32; 3]) {
        let rings = 8;
        let seg = 24;
        let base = self.verts.len() as u32;
        for j in 0..=rings {
            let phi = (j as f32 / rings as f32) * std::f32::consts::FRAC_PI_2;
            for i in 0..=seg {
                let a = TAU * i as f32 / seg as f32;
                let n = glam::Vec3::new(phi.sin() * a.cos(), phi.cos(), phi.sin() * a.sin());
                let stripe = if (i / 3) % 2 == 0 {
                    color
                } else {
                    [0.95, 0.5, 0.1]
                };
                self.v([n.x * r, y - r + n.y * r * 0.7, n.z * r], n.into(), stripe);
            }
        }
        let row = seg as u32 + 1;
        for j in 0..rings as u32 {
            for i in 0..seg as u32 {
                let a = base + j * row + i;
                self.indices
                    .extend_from_slice(&[a, a + row, a + 1, a + 1, a + row, a + row + 1]);
            }
        }
    }
}

fn kind_color(kind: PartKind) -> [f32; 3] {
    match kind {
        PartKind::Command => [0.8, 0.8, 0.82],
        PartKind::Tank => [0.92, 0.92, 0.9],
        PartKind::Engine => [0.3, 0.3, 0.3],
        PartKind::Decoupler => [0.2, 0.2, 0.22],
        PartKind::Parachute => [0.85, 0.85, 0.8],
        PartKind::Fins => [0.25, 0.25, 0.28],
        PartKind::NoseCone => [0.9, 0.9, 0.9],
        PartKind::Structural => [0.5, 0.5, 0.5],
    }
}

/// Mesh of a vessel in its own frame (origin at the bottom of the stack, +Y up the stack).
pub fn vessel_mesh(v: &Vessel) -> MeshBuilder {
    let mut m = MeshBuilder::default();
    for p in &v.parts {
        let d = &p.def;
        let color = d.color.unwrap_or_else(|| kind_color(d.kind));
        let y0 = p.y0 as f32;
        let y1 = (p.y0 + d.length) as f32;
        match d.kind {
            PartKind::Engine => {
                // Engine block plus a darker bell.
                let mid = y0 + (y1 - y0) * 0.45;
                m.frustum(
                    mid,
                    y1,
                    d.radius_top as f32 * 0.9,
                    d.radius_top as f32,
                    color,
                    40,
                    true,
                );
                m.frustum(
                    y0,
                    mid,
                    d.radius_bottom as f32,
                    d.radius_top as f32 * 0.35,
                    [0.15, 0.14, 0.14],
                    40,
                    false,
                );
            }
            PartKind::Tank => {
                m.frustum(
                    y0,
                    y1,
                    d.radius_bottom as f32,
                    d.radius_top as f32,
                    color,
                    48,
                    true,
                );
                // Painted bands to make scale and roll visible.
                let band = [0.12, 0.12, 0.14];
                m.frustum(
                    y1 - 0.35,
                    y1 - 0.05,
                    d.radius_top as f32 * 1.003,
                    d.radius_top as f32 * 1.003,
                    band,
                    48,
                    false,
                );
                let r = d.radius_bottom as f32 * 1.004;
                let len = y1 - y0;
                m.cuboid(
                    glam::Vec3::new(0.0, y0 + len * 0.5, r),
                    glam::Vec3::new(0.12, len * 0.35, 0.01),
                    [glam::Vec3::X, glam::Vec3::Y, glam::Vec3::Z],
                    band,
                );
            }
            _ => m.frustum(
                y0,
                y1,
                d.radius_bottom as f32,
                d.radius_top as f32,
                color,
                48,
                true,
            ),
        }
        for f in &p.radial {
            if let Some(fd) = &f.fins {
                let fc = f.color.unwrap_or_else(|| kind_color(PartKind::Fins));
                let r = d.radius_bottom.max(d.radius_top) as f32;
                let span = fd.span as f32;
                let chord = fd.chord as f32;
                for k in 0..4 {
                    let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
                    let out = glam::Vec3::new(a.cos(), 0.0, a.sin());
                    let side = glam::Vec3::new(-a.sin(), 0.0, a.cos());
                    m.cuboid(
                        out * (r + span * 0.5) + glam::Vec3::Y * (y0 + chord * 0.5),
                        glam::Vec3::new(span * 0.5, chord * 0.5, 0.04),
                        [out, glam::Vec3::Y, side],
                        fc,
                    );
                }
            }
        }
        if d.kind == PartKind::Parachute
            && p.chute_open > 0.02
            && let Some(c) = &d.parachute
        {
            let r = ((c.area / std::f64::consts::PI).sqrt() * p.chute_open) as f32;
            let top = y1 + 4.0 + r * 1.2;
            m.dome(top, r.max(0.3), [0.95, 0.95, 0.95]);
            // Risers.
            for k in 0..4 {
                let a = k as f32 * std::f32::consts::FRAC_PI_2;
                let dir = glam::Vec3::new(a.cos(), 0.0, a.sin());
                let p0 = glam::Vec3::Y * y1;
                let p1 = dir * r * 0.95 + glam::Vec3::Y * (top - r * 0.3);
                let mid = (p0 + p1) * 0.5;
                let along = (p1 - p0).normalize();
                let side = along.cross(glam::Vec3::Z).normalize_or(glam::Vec3::X);
                m.cuboid(
                    mid,
                    glam::Vec3::new(0.02, (p1 - p0).length() * 0.5, 0.02),
                    [side, along, side.cross(along)],
                    [0.6, 0.6, 0.6],
                );
            }
        }
    }
    m
}

/// Unit exhaust plume: from the nozzle exit (y = 0) to y = -1, radius 1 → 1.3.
pub fn plume_mesh() -> MeshBuilder {
    let mut m = MeshBuilder::default();
    let base = m.verts.len() as u32;
    let rings = 10;
    let seg = 24;
    for j in 0..=rings {
        let t = j as f32 / rings as f32;
        let r = 1.0 + 0.3 * t.sqrt() - 0.9 * t * t;
        let heat = (1.0 - t).powf(1.6);
        let col = [
            1.0 * heat + 0.2 * (1.0 - heat),
            0.75 * heat + 0.1,
            0.45 * heat + 0.25 * (1.0 - heat),
        ];
        for i in 0..=seg {
            let a = TAU * i as f32 / seg as f32;
            m.verts.push(Vertex {
                pos: [r.max(0.05) * a.cos(), -t, r.max(0.05) * a.sin()],
                normal: [a.cos(), 0.0, a.sin()],
                color: col,
            });
        }
    }
    let row = seg as u32 + 1;
    for j in 0..rings as u32 {
        for i in 0..seg as u32 {
            let a = base + j * row + i;
            m.indices
                .extend_from_slice(&[a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    m
}

/// Launch site: concrete pad, flame trench and a service tower (local ENU-like frame, +Y up).
pub fn site_mesh() -> MeshBuilder {
    let mut m = MeshBuilder::default();
    let ax = [glam::Vec3::X, glam::Vec3::Y, glam::Vec3::Z];
    let concrete = [0.32, 0.32, 0.31];
    m.cuboid(
        glam::Vec3::new(0.0, -1.5, 0.0),
        glam::Vec3::new(45.0, 1.5, 45.0),
        ax,
        concrete,
    );
    m.cuboid(
        glam::Vec3::new(0.0, -2.8, 30.0),
        glam::Vec3::new(4.0, 0.5, 18.0),
        ax,
        [0.2, 0.2, 0.2],
    );
    let steel = [0.65, 0.2, 0.15];
    m.cuboid(
        glam::Vec3::new(9.0, 20.0, 0.0),
        glam::Vec3::new(2.5, 20.0, 2.5),
        ax,
        steel,
    );
    for k in 0..8 {
        let y = 5.0 + k as f32 * 5.0;
        m.cuboid(
            glam::Vec3::new(5.5, y, 0.0),
            glam::Vec3::new(2.0, 0.25, 0.6),
            ax,
            [0.4, 0.4, 0.42],
        );
    }
    // Lightning masts.
    for (x, z) in [(30.0, 30.0), (-30.0, -30.0), (30.0, -30.0)] {
        m.cuboid(
            glam::Vec3::new(x, 30.0, z),
            glam::Vec3::new(0.5, 30.0, 0.5),
            ax,
            [0.7, 0.7, 0.7],
        );
    }
    m
}
