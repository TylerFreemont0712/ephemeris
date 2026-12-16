//! Ephemeris — the game executable.
//!
//! Usage: `ephemeris [scenario] [--map] [--screenshot out.png] [--frames N] [--advance SECONDS]`
//!
//! `--screenshot` renders N frames (default 30), saves a PNG and exits — handy for checking
//! visuals from scripts and CI-like runs. `--advance` fast-forwards the scenario first
//! (with time warp rules respected).

mod gfx;
mod hud;
mod meshgen;
mod scene;

use egui_winit::winit;
use eph_sim::Simulation;
use eph_sim::control::SasMode;
use eph_sim::math::DVec3;
use eph_sim::sim::{PHYSICS_WARP_MAX, WARP_LEVELS};
use gfx::{Gfx, MeshSlot};
use scene::{CamMode, Camera};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

#[derive(Default)]
struct Args {
    scenario: Option<String>,
    screenshot: Option<PathBuf>,
    frames: u32,
    map: bool,
    advance: f64,
    orbits: bool,
    autopilot: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        frames: 30,
        ..Default::default()
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--screenshot" => a.screenshot = it.next().map(PathBuf::from),
            "--frames" => a.frames = it.next().and_then(|s| s.parse().ok()).unwrap_or(30),
            "--advance" => a.advance = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            "--map" => a.map = true,
            "--orbits" => a.orbits = true,
            "--autopilot" => a.autopilot = true,
            "-h" | "--help" => {
                println!(
                    "ephemeris [scenario] [--map] [--orbits] [--autopilot] [--screenshot out.png] [--frames N] [--advance SECONDS]"
                );
                std::process::exit(0);
            }
            s if !s.starts_with('-') => a.scenario = Some(s.to_string()),
            other => eprintln!("ignoring unknown argument {other}"),
        }
    }
    a
}

/// Find the `data/` directory: $EPHEMERIS_DATA, ./data, or next to / above the executable.
fn find_data_dir() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("EPHEMERIS_DATA") {
        return Some(PathBuf::from(p));
    }
    let mut candidates = vec![PathBuf::from("data")];
    if let Ok(exe) = std::env::current_exe() {
        let mut d = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = d {
            candidates.push(dir.join("data"));
            d = dir.parent().map(Path::to_path_buf);
        }
    }
    candidates
        .into_iter()
        .find(|c| c.join("system.toml").is_file())
}

struct Game {
    data_dir: PathBuf,
    scenario: String,
    scenarios: Vec<String>,
    sim: Simulation,
    cam: Camera,
    site: Option<(usize, DVec3)>,
    keys: HashSet<KeyCode>,
    dragging: bool,
    last_cursor: Option<(f64, f64)>,
    hud: hud::HudState,
    mesh_key: Option<(usize, u32)>,
    /// Development/demo ascent guidance (`--autopilot` or F8).
    autopilot: Option<eph_sim::autopilot::AscentGuidance>,
}

impl Game {
    fn load(data_dir: &Path, scenario: &str, gpu: String) -> Result<Game, String> {
        let sim = eph_sim::data::load_scenario(data_dir, scenario)?;
        let site = sim.vessel.landed.map(|l| {
            let b = sim.vessel.ref_body;
            (b, l.pos_bf.normalize() * sim.system.bodies[b].radius)
        });
        Ok(Game {
            data_dir: data_dir.to_path_buf(),
            scenario: scenario.to_string(),
            scenarios: eph_sim::data::list_scenarios(data_dir),
            sim,
            cam: Camera::default(),
            site,
            keys: HashSet::new(),
            dragging: false,
            last_cursor: None,
            hud: hud::HudState {
                show_help: false,
                show_stats: true,
                fps: 0.0,
                frame_ms: 0.0,
                sim_ms: 0.0,
                paused: false,
                gpu,
            },
            mesh_key: None,
            autopilot: None,
        })
    }

    fn reload(&mut self, scenario: &str) {
        match Game::load(&self.data_dir, scenario, self.hud.gpu.clone()) {
            Ok(mut g) => {
                g.cam.mode = self.cam.mode;
                g.cam.show_orbits_in_flight = self.cam.show_orbits_in_flight;
                *self = g;
            }
            Err(e) => self.sim.log(format!("Failed to load {scenario}: {e}")),
        }
    }

    fn key_pressed(&mut self, code: KeyCode) {
        let c = &mut self.sim.controls;
        match code {
            KeyCode::Space => self.sim.stage(),
            KeyCode::KeyZ => c.throttle = 1.0,
            KeyCode::KeyX => c.throttle = 0.0,
            KeyCode::KeyT => {
                c.sas = if c.sas == SasMode::Off {
                    SasMode::Hold
                } else {
                    SasMode::Off
                };
            }
            KeyCode::Digit1 => c.sas = SasMode::Hold,
            KeyCode::Digit2 => c.sas = SasMode::Prograde,
            KeyCode::Digit3 => c.sas = SasMode::Retrograde,
            KeyCode::Digit4 => c.sas = SasMode::Normal,
            KeyCode::Digit5 => c.sas = SasMode::AntiNormal,
            KeyCode::Digit6 => c.sas = SasMode::RadialOut,
            KeyCode::Digit7 => c.sas = SasMode::RadialIn,
            KeyCode::Digit8 => c.sas = SasMode::SurfacePrograde,
            KeyCode::Digit9 => c.sas = SasMode::SurfaceRetrograde,
            KeyCode::Digit0 => c.sas = SasMode::Off,
            KeyCode::Period => {
                let i = self.sim.warp_index + 1;
                self.sim.set_warp(i);
            }
            KeyCode::Comma => {
                let i = self.sim.warp_index.saturating_sub(1);
                self.sim.set_warp(i);
            }
            KeyCode::Slash => self.sim.set_warp(0),
            KeyCode::KeyM => {
                self.cam.mode = if self.cam.mode == CamMode::Vessel {
                    CamMode::Map
                } else {
                    CamMode::Vessel
                };
            }
            KeyCode::KeyO => self.cam.show_orbits_in_flight = !self.cam.show_orbits_in_flight,
            KeyCode::KeyC => {
                let mode = self.cam.mode;
                let orbits = self.cam.show_orbits_in_flight;
                self.cam = Camera::default();
                self.cam.mode = mode;
                self.cam.show_orbits_in_flight = orbits;
            }
            KeyCode::KeyG => self.hud.show_stats = !self.hud.show_stats,
            KeyCode::F1 | KeyCode::KeyH => self.hud.show_help = !self.hud.show_help,
            KeyCode::KeyP | KeyCode::Escape => self.hud.paused = !self.hud.paused,
            KeyCode::F8 => {
                if self.autopilot.take().is_none() {
                    self.autopilot = Some(Default::default());
                    self.sim
                        .log("Autopilot: ascent guidance engaged (F8 to release)");
                } else {
                    self.sim.log("Autopilot released");
                }
            }
            KeyCode::F9 => {
                let s = self.scenario.clone();
                self.reload(&s);
            }
            _ => {}
        }
    }

    fn apply_held_keys(&mut self, dt: f64) {
        let k = |c: KeyCode| self.keys.contains(&c);
        let axis = |pos: KeyCode, neg: KeyCode| (k(pos) as i32 - k(neg) as i32) as f64;
        let mut thr = self.sim.controls.throttle;
        if k(KeyCode::ShiftLeft) || k(KeyCode::ShiftRight) {
            thr += 0.6 * dt;
        }
        if k(KeyCode::ControlLeft) || k(KeyCode::ControlRight) {
            thr -= 0.6 * dt;
        }
        let pitch = axis(KeyCode::KeyW, KeyCode::KeyS);
        let yaw = axis(KeyCode::KeyD, KeyCode::KeyA);
        let roll = axis(KeyCode::KeyQ, KeyCode::KeyE);
        let c = &mut self.sim.controls;
        c.throttle = thr.clamp(0.0, 1.0);
        c.pitch = pitch;
        c.yaw = yaw;
        c.roll = roll;
    }
}

struct App {
    args: Args,
    data_dir: PathBuf,
    game: Option<Game>,
    gfx: Option<Gfx>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    last: Instant,
    frames: u32,
    fps_timer: Instant,
    fps_frames: u32,
    want_screenshot: Option<PathBuf>,
}

impl App {
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(gfx), Some(game), Some(egui_state)) =
            (&mut self.gfx, &mut self.game, &mut self.egui_state)
        else {
            return;
        };
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        self.frames += 1;
        self.fps_frames += 1;
        if (now - self.fps_timer).as_secs_f64() > 0.5 {
            game.hud.fps = self.fps_frames as f32 / (now - self.fps_timer).as_secs_f32();
            self.fps_frames = 0;
            self.fps_timer = now;
        }
        game.hud.frame_ms = game.hud.frame_ms * 0.9 + (dt * 1000.0) as f32 * 0.1;

        game.apply_held_keys(dt);
        let t0 = Instant::now();
        if !game.hud.paused {
            if let Some(ap) = &mut game.autopilot {
                // Guidance runs every physics tick for a smooth trajectory.
                let mut left = dt.min(0.1) * game.sim.warp();
                while left > 1e-9 && !game.sim.on_rails() {
                    let step = left.min(eph_sim::sim::PHYSICS_DT);
                    ap.update(&mut game.sim);
                    game.sim.advance(step / game.sim.warp());
                    left -= step;
                }
                if ap.done() {
                    game.autopilot = None;
                }
            } else {
                game.sim.advance(dt);
            }
        }
        game.hud.sim_ms = game.hud.sim_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 * 0.1;

        // Rebuild the vessel mesh when its shape changes (staging, parachute inflation).
        let chute: u32 = game
            .sim
            .vessel
            .parts
            .iter()
            .map(|p| (p.chute_open * 20.0) as u32)
            .sum();
        let key = (game.sim.vessel.parts.len(), chute);
        if game.mesh_key != Some(key) {
            let m = meshgen::vessel_mesh(&game.sim.vessel);
            gfx.set_mesh(MeshSlot::Vessel, &m.verts, &m.indices);
            game.mesh_key = Some(key);
        }

        let tel = eph_sim::telemetry::telemetry(&game.sim);
        let raw = egui_state.take_egui_input(&gfx.window);
        let mut action = hud::HudAction::None;
        let mut full = self.egui_ctx.run_ui(raw, |ui| {
            action = hud::draw(
                ui,
                &tel,
                &game.sim.events,
                game.sim.start_time,
                &mut game.hud,
                &game.scenarios,
                &game.scenario,
            );
        });
        egui_state.handle_platform_output(&gfx.window, full.platform_output);
        let ppp = full.pixels_per_point;
        let jobs = self.egui_ctx.tessellate(full.shapes, ppp);

        let (globals, draw) = scene::build(&scene::FrameInputs {
            sim: &game.sim,
            cam: &game.cam,
            aspect: gfx.aspect(),
            site: game.site,
        });

        let mut capture = self.want_screenshot.take();
        if let Some(p) = &self.args.screenshot
            && self.frames == self.args.frames
        {
            capture = Some(p.clone());
        }
        gfx.render(
            &globals,
            &draw,
            &jobs,
            &full.textures_delta,
            ppp,
            capture.as_deref(),
        );
        full.textures_delta.clear();

        match action {
            hud::HudAction::Restart => {
                let s = game.scenario.clone();
                game.reload(&s);
            }
            hud::HudAction::Load(s) => game.reload(&s),
            hud::HudAction::None => {}
        }
        if self.args.screenshot.is_some() && self.frames >= self.args.frames {
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Ephemeris")
            .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 900.0));
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
        let gfx = match Gfx::new(window.clone(), Box::new(event_loop.owned_display_handle())) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("Graphics initialisation failed: {e}");
                event_loop.exit();
                return;
            }
        };
        let scenario = self
            .args
            .scenario
            .clone()
            .unwrap_or_else(|| "launch".into());
        let mut game = match Game::load(&self.data_dir, &scenario, gfx.adapter_info.clone()) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("Could not load scenario '{scenario}': {e}");
                event_loop.exit();
                return;
            }
        };
        if self.args.map {
            game.cam.mode = CamMode::Map;
        }
        game.cam.show_orbits_in_flight = self.args.orbits;
        if self.args.autopilot {
            game.autopilot = Some(Default::default());
        }
        if let (true, Some(ap)) = (self.args.advance > 0.0, game.autopilot.as_mut()) {
            // Fly the ascent headless at full physics fidelity.
            let target = game.sim.time + self.args.advance;
            while game.sim.time < target && game.sim.vessel.destroyed.is_none() {
                ap.update(&mut game.sim);
                game.sim.advance(eph_sim::sim::PHYSICS_DT);
            }
        } else if self.args.advance > 0.0 {
            // Fast-forward: use rails warp where allowed, physics otherwise.
            let target = game.sim.time + self.args.advance;
            game.sim.set_warp(WARP_LEVELS.len() - 1);
            while game.sim.time < target && game.sim.vessel.destroyed.is_none() {
                let left = target - game.sim.time;
                if game.sim.on_rails() {
                    game.sim.advance((left / game.sim.warp()).min(0.1));
                } else {
                    game.sim.set_warp(PHYSICS_WARP_MAX);
                    game.sim.advance(0.1);
                }
            }
            game.sim.set_warp(0);
        }
        let mut st = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            Some(gfx.device.limits().max_texture_dimension_2d as usize),
        );
        st.set_max_texture_side(gfx.device.limits().max_texture_dimension_2d as usize);
        let mesh = meshgen::plume_mesh();
        let mut gfx = gfx;
        gfx.set_mesh(MeshSlot::Plume, &mesh.verts, &mesh.indices);
        let site = meshgen::site_mesh();
        gfx.set_mesh(MeshSlot::Site, &site.verts, &site.indices);
        self.egui_state = Some(st);
        self.gfx = Some(gfx);
        self.game = Some(game);
        self.last = Instant::now();
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let consumed = match (&mut self.egui_state, &self.gfx) {
            (Some(st), Some(gfx)) => st.on_window_event(&gfx.window, &event).consumed,
            _ => false,
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(g) = &mut self.gfx {
                    g.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            WindowEvent::KeyboardInput { event, .. } => {
                let Some(game) = &mut self.game else { return };
                if let PhysicalKey::Code(code) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if consumed && self.egui_ctx.egui_wants_keyboard_input() {
                                return;
                            }
                            if !event.repeat {
                                if code == KeyCode::F12 {
                                    let name = format!(
                                        "ephemeris-{}.png",
                                        std::time::SystemTime::now()
                                            .duration_since(std::time::UNIX_EPOCH)
                                            .map(|d| d.as_secs())
                                            .unwrap_or(0)
                                    );
                                    game.sim.log(format!("Screenshot: {name}"));
                                    self.want_screenshot = Some(PathBuf::from(name));
                                } else {
                                    game.key_pressed(code);
                                }
                            }
                            game.keys.insert(code);
                        }
                        ElementState::Released => {
                            game.keys.remove(&code);
                        }
                    }
                }
            }
            WindowEvent::Focused(false) => {
                if let Some(game) = &mut self.game {
                    game.keys.clear();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some(game) = &mut self.game else { return };
                if matches!(button, MouseButton::Right | MouseButton::Middle)
                    || (button == MouseButton::Left && !self.egui_ctx.is_pointer_over_egui())
                {
                    game.dragging = state == ElementState::Pressed;
                    game.last_cursor = None;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let Some(game) = &mut self.game else { return };
                if game.dragging {
                    if let Some((x, y)) = game.last_cursor {
                        game.cam.rotate(position.x - x, position.y - y);
                    }
                    game.last_cursor = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let Some(game) = &mut self.game else { return };
                if self.egui_ctx.is_pointer_over_egui() {
                    return;
                }
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64,
                    MouseScrollDelta::PixelDelta(p) => p.y / 40.0,
                };
                game.cam.zoom(steps);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(g) = &self.gfx {
            g.window.request_redraw();
        }
    }
}

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn,naga=warn"),
    )
    .init();
    let args = parse_args();
    let Some(data_dir) = find_data_dir() else {
        eprintln!(
            "Could not find the data/ directory. Run from the repository root or set EPHEMERIS_DATA."
        );
        std::process::exit(1);
    };
    log::info!("data directory: {}", data_dir.display());
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        args,
        data_dir,
        game: None,
        gfx: None,
        egui_ctx: egui::Context::default(),
        egui_state: None,
        last: Instant::now(),
        frames: 0,
        fps_timer: Instant::now(),
        fps_frames: 0,
        want_screenshot: None,
    };
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("event loop error: {e}");
    }
}
