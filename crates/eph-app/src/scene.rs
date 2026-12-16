//! Turns simulation state into GPU data, in camera-relative coordinates (floating origin):
//! every position is computed in f64 relative to the camera and only then cast to f32.

use crate::gfx::{BodyGpu, DrawList, Globals, Instance, LineVertex, MAX_BODIES, MeshSlot};
use eph_sim::Simulation;
use eph_sim::math::*;
use eph_sim::orbit::{conic_points, orbit_from_state};
use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CamMode {
    Vessel,
    Map,
}

pub struct Camera {
    pub mode: CamMode,
    pub yaw: f64,
    pub pitch: f64,
    pub dist_vessel: f64,
    pub dist_map: f64,
    pub fov_y: f64,
    pub show_orbits_in_flight: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            mode: CamMode::Vessel,
            yaw: 200f64.to_radians(),
            pitch: 10f64.to_radians(),
            dist_vessel: 70.0,
            dist_map: 0.0,
            fov_y: 55f64.to_radians(),
            show_orbits_in_flight: false,
        }
    }
}

impl Camera {
    pub fn rotate(&mut self, dx: f64, dy: f64) {
        self.yaw -= dx * 0.005;
        self.pitch = (self.pitch + dy * 0.005).clamp(-1.55, 1.55);
    }

    pub fn zoom(&mut self, steps: f64) {
        let f = 1.15f64.powf(-steps);
        match self.mode {
            CamMode::Vessel => self.dist_vessel = (self.dist_vessel * f).clamp(4.0, 5.0e7),
            CamMode::Map => self.dist_map = (self.dist_map * f).clamp(1.0e3, 1.0e13),
        }
    }

    /// Eye position, look direction and up vector in the reference body's frame.
    pub fn eye(&self, sim: &Simulation) -> (DVec3, DVec3, DVec3) {
        let b = sim.vessel.ref_body;
        match self.mode {
            CamMode::Vessel => {
                let (east, north, up) = sim.system.enu(b, sim.vessel.r);
                let (sy, cy) = self.yaw.sin_cos();
                let (sp, cp) = self.pitch.sin_cos();
                let off = (north * cy + east * sy) * cp + up * sp;
                let eye = sim.vessel.r + off * self.dist_vessel;
                (eye, -off, up)
            }
            CamMode::Map => {
                let axis = sim.system.spin_axis(b);
                let e1 = (DVec3::X - axis * axis.x).normalize();
                let e2 = axis.cross(e1);
                let (sy, cy) = self.yaw.sin_cos();
                let (sp, cp) = self.pitch.sin_cos();
                let off = (e1 * cy + e2 * sy) * cp + axis * sp;
                let r = sim.system.bodies[b].radius;
                let dist = if self.dist_map <= 0.0 {
                    r * 4.0
                } else {
                    self.dist_map.max(r * 1.05)
                };
                (off * dist, -off, axis)
            }
        }
    }
}

fn v3(v: DVec3) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

fn style_id(style: &str) -> f32 {
    match style {
        "star" => 0.0,
        "earth" => 1.0,
        "moon" | "rocky" => 2.0,
        "mars" => 3.0,
        "gas" => 4.0,
        "ice" => 5.0,
        _ => 6.0,
    }
}

pub struct FrameInputs<'a> {
    pub sim: &'a Simulation,
    pub cam: &'a Camera,
    pub aspect: f32,
    /// Launch site in the body-fixed frame of `site_body` (surface point), if any.
    pub site: Option<(usize, DVec3)>,
}

pub fn build(inp: &FrameInputs) -> (Globals, DrawList) {
    let sim = inp.sim;
    let b = sim.vessel.ref_body;
    let t = sim.time;
    let (eye, fwd, up) = inp.cam.eye(sim);
    let near = 0.2f32;
    let view = glam::camera::rh::view::look_to_mat4(Vec3::ZERO, v3(fwd), v3(up));
    // WebGPU clip space: z in [0, 1], y up — same as DirectX.
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(
        inp.cam.fov_y as f32,
        inp.aspect,
        near,
    );
    let vp = proj * view;

    let origin_abs = sim.system.position(b, t) + eye;
    let mut g = Globals {
        view_proj: vp.to_cols_array_2d(),
        inv_view_proj: vp.inverse().to_cols_array_2d(),
        cam_fwd: [fwd.x as f32, fwd.y as f32, fwd.z as f32, near],
        ..Default::default()
    };

    // Bodies, nearest first so the most relevant ones survive the 16-body cap.
    let mut order: Vec<(f64, usize)> = sim
        .system
        .bodies
        .iter()
        .enumerate()
        .map(|(i, _)| ((sim.system.position(i, t) - origin_abs).length(), i))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut n = 0;
    for (dist, i) in order.into_iter().take(MAX_BODIES) {
        let body = &sim.system.bodies[i];
        let c = sim.system.position(i, t) - origin_abs;
        let rot = DMat3::from_quat(sim.system.rotation(i, t));
        let (atmo_h, dens, tint) = match (&body.atmosphere, body.style.as_str()) {
            (Some(_), "earth") => (100_000.0, 1.0, [1.0, 1.0, 1.0]),
            (Some(_), "mars") => (60_000.0, 0.08, [3.0, 1.6, 0.8]),
            (Some(_), _) => (150_000.0, 2.5, [1.0, 0.9, 0.6]),
            _ => (0.0, 0.0, [1.0, 1.0, 1.0]),
        };
        let r = body.radius;
        let c2r2 = (dist - r) * (dist + r);
        g.bodies[n] = BodyGpu {
            center: [c.x as f32, c.y as f32, c.z as f32, r as f32],
            color: [
                body.color[0],
                body.color[1],
                body.color[2],
                style_id(&body.style),
            ],
            atmo: [atmo_h as f32, dens, 0.0, c2r2 as f32],
            rx: [
                rot.x_axis.x as f32,
                rot.x_axis.y as f32,
                rot.x_axis.z as f32,
                0.0,
            ],
            ry: [
                rot.y_axis.x as f32,
                rot.y_axis.y as f32,
                rot.y_axis.z as f32,
                0.0,
            ],
            rz: [
                rot.z_axis.x as f32,
                rot.z_axis.y as f32,
                rot.z_axis.z as f32,
                0.0,
            ],
            tint: [tint[0], tint[1], tint[2], 0.0],
        };
        n += 1;
    }
    let sun_idx = 0;
    let sun_rel = sim.system.position(sun_idx, t) - origin_abs;
    let sun_r = sim.system.bodies[sun_idx].radius;

    // Sunlight at the vessel: direction and whether the reference body eclipses it.
    let vessel_abs = sim.system.position(b, t) + sim.vessel.r;
    let to_sun = sim.system.position(sun_idx, t) - vessel_abs;
    let sdir = to_sun.normalize();
    let mut vis = 1.0;
    for (i, body) in sim.system.bodies.iter().enumerate() {
        if i == sun_idx {
            continue;
        }
        let pc = sim.system.position(i, t) - vessel_abs;
        let along = pc.dot(sdir);
        if along > 0.0 && along < to_sun.length() {
            let perp = (pc - sdir * along).length();
            if perp < body.radius {
                vis = 0.0;
            }
        }
    }
    g.sun = [
        sun_rel.x as f32,
        sun_rel.y as f32,
        sun_rel.z as f32,
        sun_r as f32,
    ];
    g.light = [sdir.x as f32, sdir.y as f32, sdir.z as f32, vis];
    g.params = [(t % 1.0e6) as f32, 1.0, n as f32, 0.0];

    // Meshes.
    let mut draw = DrawList {
        opaque: Vec::new(),
        additive: Vec::new(),
        lines: Vec::new(),
    };
    let v = &sim.vessel;
    let mp = v.mass_props();
    let rel = v.r - eye;
    let q = v.attitude;
    let rot = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
    let vessel_m = Mat4::from_rotation_translation(rot, v3(rel))
        * Mat4::from_translation(Vec3::new(0.0, -mp.com_y as f32, 0.0));
    if v.destroyed.is_none() {
        draw.opaque.push((
            MeshSlot::Vessel,
            Instance {
                model: vessel_m.to_cols_array_2d(),
                tint: [1.0, 1.0, 1.0, 0.0],
            },
        ));
        let p = sim.diag.atmo.pressure;
        let p0 = sim.system.bodies[b]
            .atmosphere
            .as_ref()
            .map_or(101_325.0, |a| a.surface_pressure());
        let vac = (1.0 - p / p0).clamp(0.0, 1.0) as f32;
        for part in &v.parts {
            if !part.engine_burning {
                continue;
            }
            let Some(e) = &part.def.engine else { continue };
            let thr = eph_sim::propulsion::effective_throttle(e, sim.controls.throttle) as f32;
            let r = part.def.radius_bottom as f32 * 0.85;
            let len = (6.0 + 40.0 * vac)
                * (0.4 + 0.6 * thr)
                * (e.thrust_vac as f32 / 1.0e6).sqrt().max(0.5);
            let spread = 1.0 + 2.5 * vac;
            let m = vessel_m
                * Mat4::from_translation(Vec3::new(0.0, part.y0 as f32, 0.0))
                * Mat4::from_scale(Vec3::new(r * spread, len, r * spread));
            let flicker = 0.9 + 0.1 * ((t * 37.0).sin() as f32);
            draw.additive.push((
                MeshSlot::Plume,
                Instance {
                    model: m.to_cols_array_2d(),
                    tint: [
                        0.9 * thr * flicker,
                        0.55 * thr * flicker,
                        0.35 * thr * flicker,
                        1.0,
                    ],
                },
            ));
        }
    }
    if let Some((site_body, site_bf)) = inp.site
        && site_body == b
    {
        let rot_b = sim.system.rotation(b, t);
        let pos = rot_b * site_bf;
        if (pos - eye).length() < 200_000.0 {
            let (east, north, up) = sim.system.enu(b, pos);
            let basis = Mat4::from_cols(
                v3(north).extend(0.0),
                v3(up).extend(0.0),
                v3(east).extend(0.0),
                v3(pos - eye).extend(1.0),
            );
            draw.opaque.push((
                MeshSlot::Site,
                Instance {
                    model: basis.to_cols_array_2d(),
                    tint: [1.0, 1.0, 1.0, 0.0],
                },
            ));
        }
    }

    // Orbit lines.
    let show = inp.cam.mode == CamMode::Map || inp.cam.show_orbits_in_flight;
    if show {
        let body = &sim.system.bodies[b];
        // Lines are clipped against the near plane here, in f64: some GPUs rasterise
        // f32 segments that straddle the camera plane at 1e9+ m into screen-filling garbage.
        let push_strip =
            |lines: &mut Vec<LineVertex>, pts: &[DVec3], offset: DVec3, color: [f32; 4]| {
                for w in pts.windows(2) {
                    push_segment(lines, w[0] + offset - eye, w[1] + offset - eye, fwd, color);
                }
            };
        if v.landed.is_none() {
            let pts = conic_points(v.r, v.v, body.gm, body.soi.min(1e13), 360);
            push_strip(&mut draw.lines, &pts, DVec3::ZERO, [0.25, 0.9, 1.0, 0.95]);
            // Apsis markers.
            let info = orbit_from_state(v.r, v.v, body.gm);
            let size = (eye - v.r).length().max(body.radius) * 0.012;
            let pe_dir = if info.ecc > 1e-6 {
                info.e_vec / info.ecc
            } else {
                v.r.normalize()
            };
            let mut markers = vec![(pe_dir * info.periapsis, [1.0, 0.55, 0.2, 1.0])];
            if info.ecc < 1.0 && info.apoapsis < body.soi {
                markers.push((-pe_dir * info.apoapsis, [0.4, 0.7, 1.0, 1.0]));
            }
            for (p, col) in markers {
                for axis in [DVec3::X, DVec3::Y, DVec3::Z] {
                    push_segment(
                        &mut draw.lines,
                        p - axis * size - eye,
                        p + axis * size - eye,
                        fwd,
                        col,
                    );
                }
            }
        }
        let kids: Vec<usize> = sim.system.children(b).collect();
        for c in kids {
            let (rc, vc) = sim.system.relative_state(c, b, t);
            let cb = &sim.system.bodies[c];
            let pts = conic_points(rc, vc, body.gm + cb.gm, 1e15, 256);
            push_strip(&mut draw.lines, &pts, DVec3::ZERO, [0.6, 0.6, 0.65, 0.6]);
        }
        if let Some(p) = body.parent {
            let (rp, vp) = sim.system.relative_state(b, p, t);
            let pts = conic_points(rp, vp, sim.system.bodies[p].gm + body.gm, 1e15, 512);
            push_strip(&mut draw.lines, &pts, -rp, [0.9, 0.7, 0.3, 0.5]);
        }
    }

    (g, draw)
}

/// Append one camera-relative segment, clipped to the near side of the camera.
fn push_segment(lines: &mut Vec<LineVertex>, a: DVec3, b: DVec3, fwd: DVec3, color: [f32; 4]) {
    const NEAR: f64 = 1.0;
    let da = a.dot(fwd);
    let db = b.dot(fwd);
    if da < NEAR && db < NEAR {
        return;
    }
    let (mut a, mut b) = (a, b);
    if da < NEAR {
        a = a + (b - a) * ((NEAR - da) / (db - da));
    } else if db < NEAR {
        b = a + (b - a) * ((NEAR - da) / (db - da));
    }
    lines.push(LineVertex {
        pos: v3(a).into(),
        color,
    });
    lines.push(LineVertex {
        pos: v3(b).into(),
        color,
    });
}
