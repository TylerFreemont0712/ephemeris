//! The heads-up display (egui). Reads only [`Telemetry`]; owns no game state.

use egui::{Align2, Color32, RichText};
use eph_sim::sim::{Event, PHYSICS_WARP_MAX};
use eph_sim::telemetry::Telemetry;

pub struct HudState {
    pub show_help: bool,
    pub show_stats: bool,
    pub fps: f32,
    pub frame_ms: f32,
    pub sim_ms: f32,
    pub paused: bool,
    pub gpu: String,
}

pub enum HudAction {
    None,
    Restart,
    Load(String),
}

pub fn fmt_dist(m: f64) -> String {
    if !m.is_finite() {
        return "—".into();
    }
    let a = m.abs();
    if a < 10_000.0 {
        format!("{m:.0} m")
    } else if a < 1.0e7 {
        format!("{:.2} km", m / 1e3)
    } else if a < 1.0e10 {
        format!("{:.0} km", m / 1e3)
    } else {
        format!("{:.4} AU", m / eph_sim::math::AU)
    }
}

pub fn fmt_time(s: f64) -> String {
    if !s.is_finite() {
        return "—".into();
    }
    let neg = s < 0.0;
    let mut s = s.abs();
    let d = (s / 86_400.0).floor();
    s -= d * 86_400.0;
    let h = (s / 3600.0).floor();
    s -= h * 3600.0;
    let m = (s / 60.0).floor();
    s -= m * 60.0;
    let sign = if neg { "-" } else { "" };
    if d > 0.0 {
        format!("{sign}{d:.0}d {h:02.0}:{m:02.0}:{s:02.0}")
    } else {
        format!("{sign}{h:02.0}:{m:02.0}:{s:04.1}")
    }
}

/// Seconds since J2000 → calendar UTC-ish string (ignores the ~64 s TT−UTC offset).
pub fn fmt_date(t: f64) -> String {
    let secs = t + 43_200.0; // J2000 is noon on 2000-01-01
    let days = (secs / 86_400.0).floor() as i64;
    let rem = secs - days as f64 * 86_400.0;
    // Days since 2000-01-01 → civil date (Howard Hinnant's algorithm).
    let z = days + 730_425; // days since 0000-03-01
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let h = (rem / 3600.0).floor();
    let mi = ((rem - h * 3600.0) / 60.0).floor();
    let s = rem - h * 3600.0 - mi * 60.0;
    format!("{y:04}-{m:02}-{d:02} {h:02.0}:{mi:02.0}:{s:02.0} UTC")
}

fn row(ui: &mut egui::Ui, k: &str, v: String) {
    ui.label(RichText::new(k).color(Color32::from_gray(150)).monospace());
    ui.label(RichText::new(v).monospace().color(Color32::from_gray(235)));
    ui.end_row();
}

fn panel(
    ctx: &egui::Context,
    title: &str,
    anchor: Align2,
    offset: [f32; 2],
    add: impl FnOnce(&mut egui::Ui),
) {
    egui::Window::new(title)
        .anchor(anchor, offset)
        .resizable(false)
        .collapsible(true)
        .frame(
            egui::Frame::window(&ctx.global_style())
                .fill(Color32::from_rgba_unmultiplied(12, 14, 20, 200)),
        )
        .show(ctx, add);
}

pub fn draw(
    ui: &mut egui::Ui,
    t: &Telemetry,
    events: &[Event],
    start_time: f64,
    hud: &mut HudState,
    scenarios: &[String],
    current: &str,
) -> HudAction {
    let mut action = HudAction::None;
    let ctx = &ui.ctx().clone();

    egui::Panel::top("top")
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(8, 10, 14, 210))
                .inner_margin(6.0),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("EPHEMERIS")
                        .strong()
                        .color(Color32::from_rgb(120, 200, 255)),
                );
                ui.separator();
                ui.label(RichText::new(fmt_date(t.time)).monospace());
                ui.separator();
                ui.label(RichText::new(format!("MET {}", fmt_time(t.met))).monospace());
                ui.separator();
                let mode = if t.on_rails { "ON RAILS" } else { "PHYSICS" };
                let wc = if t.warp > 1.0 {
                    Color32::YELLOW
                } else {
                    Color32::from_gray(200)
                };
                ui.label(
                    RichText::new(format!("WARP {:>9}x  {mode}", t.warp))
                        .monospace()
                        .color(wc),
                );
                if hud.paused {
                    ui.label(RichText::new("PAUSED").strong().color(Color32::LIGHT_RED));
                }
                ui.separator();
                egui::ComboBox::from_id_salt("scenario")
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for s in scenarios {
                            if ui.selectable_label(s == current, s).clicked() {
                                action = HudAction::Load(s.clone());
                            }
                        }
                    });
                if ui.button("Restart (F9)").clicked() {
                    action = HudAction::Restart;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{:.0} fps  frame {:.1} ms  sim {:.2} ms  ticks {}  rails evals {}",
                            hud.fps, hud.frame_ms, hud.sim_ms, t.physics_steps, t.rails_evals
                        ))
                        .monospace()
                        .small()
                        .color(Color32::from_gray(140)),
                    );
                });
            });
        });

    panel(ctx, "Flight", Align2::LEFT_TOP, [10.0, 40.0], |ui| {
        let sc = match t.situation {
            "DESTROYED" => Color32::LIGHT_RED,
            "ORBITING" => Color32::LIGHT_GREEN,
            "ESCAPING" => Color32::from_rgb(200, 150, 255),
            _ => Color32::from_rgb(255, 210, 120),
        };
        ui.label(
            RichText::new(format!("{} — {}", t.situation, t.body))
                .strong()
                .color(sc),
        );
        egui::Grid::new("flight")
            .num_columns(2)
            .spacing([14.0, 2.0])
            .show(ui, |ui| {
                row(ui, "Altitude", fmt_dist(t.altitude));
                row(ui, "Vertical spd", format!("{:+.1} m/s", t.vertical_speed));
                row(ui, "Surface spd", format!("{:.1} m/s", t.surface_speed));
                row(ui, "Horizontal", format!("{:.1} m/s", t.horizontal_speed));
                row(ui, "Orbital spd", format!("{:.1} m/s", t.orbital_speed));
                row(
                    ui,
                    "Pitch / Hdg",
                    format!("{:5.1}° / {:5.1}°", t.pitch, t.heading),
                );
                row(ui, "Rot. rate", format!("{:.2} °/s", t.angular_rate));
                row(ui, "Mach", format!("{:.2}", t.mach));
                row(
                    ui,
                    "Dyn. press.",
                    format!("{:.2} kPa", t.dynamic_pressure / 1e3),
                );
                row(ui, "AoA", format!("{:.1}°", t.aoa));
                row(ui, "G-load", format!("{:.2} g", t.g_load));
                row(ui, "Drag", format!("{:.1} kN", t.drag / 1e3));
                row(
                    ui,
                    "Stability",
                    t.static_margin
                        .filter(|_| t.dynamic_pressure > 200.0)
                        .map_or("—".into(), |s| {
                            format!(
                                "{s:+.2} cal {}",
                                if s > 0.0 { "stable" } else { "UNSTABLE" }
                            )
                        }),
                );
                row(
                    ui,
                    "Lat / Lon",
                    format!("{:.3}° / {:.3}°", t.latitude, t.longitude),
                );
            });
    });

    panel(ctx, "Vehicle", Align2::LEFT_BOTTOM, [10.0, -40.0], |ui| {
        ui.add(
            egui::ProgressBar::new(t.throttle as f32)
                .text(format!("Throttle {:.0}%", t.throttle * 100.0))
                .desired_width(260.0),
        );
        egui::Grid::new("veh")
            .num_columns(2)
            .spacing([14.0, 2.0])
            .show(ui, |ui| {
                row(ui, "Thrust", format!("{:.1} kN", t.thrust / 1e3));
                row(ui, "TWR", format!("{:.2}", t.twr));
                row(ui, "Mass", format!("{:.2} t", t.mass / 1e3));
                row(ui, "Propellant", format!("{:.2} t", t.propellant / 1e3));
                row(ui, "SAS", t.sas.label().to_string());
                row(
                    ui,
                    "Next stage",
                    if t.next_stage >= 0 {
                        t.next_stage.to_string()
                    } else {
                        "—".into()
                    },
                );
                row(
                    ui,
                    "Ctrl torque",
                    format!(
                        "{:.0} / {:.0} kN·m",
                        t.control_authority.x / 1e3,
                        t.control_authority.y / 1e3
                    ),
                );
            });
        ui.separator();
        ui.label(
            RichText::new("Δv by burn (bottom first)")
                .small()
                .color(Color32::from_gray(150)),
        );
        egui::Grid::new("dv")
            .num_columns(5)
            .spacing([10.0, 1.0])
            .show(ui, |ui| {
                for h in ["engine", "Δv here", "Δv vac", "TWR", "burn"] {
                    ui.label(RichText::new(h).small().color(Color32::from_gray(140)));
                }
                ui.end_row();
                for s in &t.stages {
                    let name: String = s.label.chars().take(18).collect();
                    ui.label(RichText::new(name).small().monospace());
                    ui.label(RichText::new(format!("{:.0}", s.dv_here)).monospace());
                    ui.label(RichText::new(format!("{:.0}", s.dv_vac)).monospace());
                    ui.label(RichText::new(format!("{:.2}", s.twr_here)).monospace());
                    ui.label(RichText::new(fmt_time(s.burn_time)).monospace());
                    ui.end_row();
                }
            });
        ui.label(
            RichText::new(format!(
                "Total Δv: {:.0} m/s here, {:.0} m/s vacuum",
                t.dv_total_here, t.dv_total_vac
            ))
            .monospace(),
        );
    });

    panel(ctx, "Orbit", Align2::RIGHT_TOP, [-10.0, 40.0], |ui| {
        egui::Grid::new("orbit")
            .num_columns(2)
            .spacing([14.0, 2.0])
            .show(ui, |ui| {
                row(ui, "Apoapsis", fmt_dist(t.apoapsis_alt));
                row(ui, "Periapsis", fmt_dist(t.periapsis_alt));
                row(ui, "Time to Ap", fmt_time(t.orbit.time_to_apoapsis));
                row(ui, "Time to Pe", fmt_time(t.orbit.time_to_periapsis));
                row(
                    ui,
                    "Inclination",
                    format!("{:.3}°", t.orbit.inc.to_degrees()),
                );
                row(ui, "Eccentricity", format!("{:.5}", t.orbit.ecc));
                row(ui, "Semi-major", fmt_dist(t.orbit.sma));
                row(ui, "Period", fmt_time(t.orbit.period));
                row(ui, "SOI radius", fmt_dist(t.soi));
                row(ui, "Local g", format!("{:.3} m/s²", t.local_g));
            });
    });

    panel(
        ctx,
        "Environment & Thermal",
        Align2::RIGHT_BOTTOM,
        [-10.0, -40.0],
        |ui| {
            egui::Grid::new("env")
                .num_columns(2)
                .spacing([14.0, 2.0])
                .show(ui, |ui| {
                    row(ui, "Pressure", format!("{:.3} kPa", t.pressure / 1e3));
                    row(ui, "Density", format!("{:.3e} kg/m³", t.density));
                    row(ui, "Temperature", format!("{:.1} K", t.temperature));
                    row(ui, "Speed of sound", format!("{:.1} m/s", t.speed_of_sound));
                    row(
                        ui,
                        "Wind",
                        format!("{:.1} m/s from {:03.0}°", t.wind_speed, t.wind_from),
                    );
                    row(ui, "Heat flux", format!("{:.1} kW/m²", t.heat_flux / 1e3));
                    row(ui, "Leading part", t.lead_part.clone());
                });
            let frac = (t.lead_temp / t.lead_max_temp.max(1.0)) as f32;
            let col = if frac > 0.85 {
                Color32::RED
            } else if frac > 0.6 {
                Color32::from_rgb(255, 160, 60)
            } else {
                Color32::from_rgb(90, 160, 90)
            };
            ui.add(
                egui::ProgressBar::new(frac.clamp(0.0, 1.0))
                    .fill(col)
                    .text(format!(
                        "Skin {:.0} / {:.0} K",
                        t.lead_temp, t.lead_max_temp
                    ))
                    .desired_width(260.0),
            );
            if t.ablator_max > 0.0 {
                ui.add(
                    egui::ProgressBar::new((t.ablator / t.ablator_max) as f32)
                        .text(format!(
                            "Ablator {:.0} / {:.0} kg",
                            t.ablator, t.ablator_max
                        ))
                        .desired_width(260.0),
                );
            }
            if hud.show_stats {
                ui.separator();
                egui::Grid::new("rec")
                    .num_columns(2)
                    .spacing([14.0, 2.0])
                    .show(ui, |ui| {
                        row(ui, "Max Q", format!("{:.1} kPa", t.max_q / 1e3));
                        row(ui, "Max G", format!("{:.2} g", t.max_g));
                        row(ui, "Max Mach", format!("{:.2}", t.max_mach));
                        row(
                            ui,
                            "Max heat",
                            format!("{:.0} kW/m²", t.max_heat_flux / 1e3),
                        );
                        row(ui, "Max alt", fmt_dist(t.max_altitude));
                    });
            }
        },
    );

    egui::Area::new(egui::Id::unique("events"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -10.0])
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for e in events
                    .iter()
                    .rev()
                    .take(5)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    ui.label(
                        RichText::new(format!("T+{}  {}", fmt_time(e.time - start_time), e.text))
                            .monospace()
                            .color(Color32::from_gray(210))
                            .background_color(Color32::from_rgba_unmultiplied(0, 0, 0, 140)),
                    );
                }
                ui.label(
                    RichText::new("F1 help · M map · O orbits · Space stage · ,/. warp")
                        .small()
                        .color(Color32::from_gray(130)),
                );
            });
        });

    if let Some(d) = &t.destroyed {
        egui::Area::new(egui::Id::unique("dead"))
            .anchor(Align2::CENTER_CENTER, [0.0, -80.0])
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("MISSION LOST")
                        .size(32.0)
                        .strong()
                        .color(Color32::LIGHT_RED),
                );
                ui.label(RichText::new(d).size(16.0));
                ui.label(
                    RichText::new("Press F9 to restart")
                        .size(14.0)
                        .color(Color32::from_gray(180)),
                );
            });
    }

    if hud.show_help {
        egui::Window::new("Controls")
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .open(&mut hud.show_help)
            .show(ctx, |ui| {
                egui::Grid::new("help").num_columns(2).spacing([20.0, 3.0]).show(ui, |ui| {
                    for (k, v) in [
                        ("Space", "Activate next stage"),
                        ("Shift / Ctrl", "Throttle up / down"),
                        ("Z / X", "Full throttle / cut throttle"),
                        ("W / S", "Pitch (nose towards / away from the belly)"),
                        ("A / D", "Yaw left / right"),
                        ("Q / E", "Roll"),
                        ("T", "SAS hold on/off"),
                        ("1 … 9, 0", "SAS: hold, pro, retro, normal, anti-normal, radial out, radial in, surface pro, surface retro, off"),
                        (", / .", "Time warp down / up (above 4x the craft goes on rails)"),
                        ("/", "Back to 1x"),
                        ("M", "Toggle map view"),
                        ("O", "Show orbit lines in flight view"),
                        ("Right-drag / wheel", "Orbit and zoom the camera"),
                        ("C", "Reset camera"),
                        ("G", "Flight records"),
                        ("P / Esc", "Pause"),
                        ("F8", "Ascent autopilot (dev/demo aid)"),
                        ("F9", "Restart scenario (reloads data files)"),
                        ("F12", "Screenshot"),
                    ] {
                        ui.label(RichText::new(k).monospace().strong());
                        ui.label(v);
                        ui.end_row();
                    }
                });
                ui.separator();
                ui.label(format!("GPU: {}", hud.gpu));
                ui.label(format!("Physics tick {} ms · on-rails above {}x warp", eph_sim::sim::PHYSICS_DT * 1000.0, eph_sim::sim::WARP_LEVELS[PHYSICS_WARP_MAX]));
            });
    }

    action
}
