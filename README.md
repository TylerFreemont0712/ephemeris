# Ephemeris

**A hard-science spaceflight sandbox with its own engine, written in Rust.**

Think Kerbal Space Program at real scale, with physics you can trust and stats for
everything. You fly the real solar system on real numbers: a full-size Earth with a
U.S. Standard Atmosphere, jet-stream winds, transonic drag rise, reentry heating with
ablative shields, pressure-dependent engine performance and n-body gravity with
Earth's oblateness. Reaching orbit leaves you about 300 m/s of margin with the default
rocket. That's on purpose.

![Liftoff](docs/images/liftoff.png)

| Max-Q at Mach 1.2 | Low Earth orbit | Map view |
|---|---|---|
| ![](docs/images/max-q.png) | ![](docs/images/orbit.png) | ![](docs/images/map.png) |

## Running it

You need a [Rust toolchain](https://rustup.rs) (stable, 1.85+) and a GPU with Vulkan, DX12 or Metal.

```bash
cargo run --release -p eph-app
```

Choose a scenario by name (the files are in `data/scenarios/`):

```bash
cargo run --release -p eph-app -- orbit
```

It works on **Linux** (Vulkan, X11/Wayland) and **Windows** (DX12/Vulkan). Run it from the
repository root, or set `EPHEMERIS_DATA` to the `data/` folder.

Developer flags: `--autopilot` (fly the ascent guidance), `--advance <seconds>`,
`--map`, `--orbits`, `--screenshot out.png --frames N` (render, save and quit).

## Controls

| Key | Action |
|---|---|
| Space | Next stage |
| Shift / Ctrl, Z / X | Throttle up / down, full / cut |
| W S · A D · Q E | Pitch · yaw · roll |
| T, 1–9, 0 | SAS hold toggle; hold, prograde, retrograde, normal, anti-normal, radial out/in, surface pro/retro; off |
| , . / | Time warp down / up / reset (above 4× the craft goes "on rails") |
| M · O | Map view · orbit lines in flight |
| Right-drag, wheel | Camera |
| F1 | Help · F8 ascent autopilot · F9 restart (reloads data files) · F12 screenshot |

**Your first launch:** Space to ignite, Z for full throttle. Hold W briefly at about
100 m/s to start tipping east, and let the nose follow the velocity vector through
max-Q. Stage when the booster flames out, then build horizontal speed until the
periapsis clears about 140 km.

## Layout

```
crates/eph-sim   flight physics: no graphics, f64, unit-tested, runs headless
crates/eph-app   the game: winit window, wgpu renderer, egui HUD, input
data/            solar system, parts, crafts and scenarios (TOML, easy to mod)
docs/DESIGN.md   physics models, frames, performance strategy, roadmap
```

`cargo test --workspace` runs the physics tests. The headless benchmark flies a full
ascent to orbit at about 2,400× real time on one core:

```bash
cargo run --release -p eph-sim --example ascent
```

## License

MIT
