# Ephemeris: notes for Claude

A hard-science spaceflight game with its own engine, written in Rust. Read `docs/DESIGN.md` first.

## Layout
- `crates/eph-sim`: physics. f64, SI units, no graphics dependencies. Every model has unit tests.
- `crates/eph-app`: the game (`ephemeris` binary): winit + wgpu renderer (`gfx.rs`, WGSL in
  `src/shaders/`), scene building in f64 → camera-relative f32 (`scene.rs`), egui HUD (`hud.rs`).
- `data/`: TOML for the solar system, parts, crafts and scenarios. Prefer data changes over code changes.

## Commands
- Tests: `cargo test --workspace`
- Lint (CI uses `-D warnings`): `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings`
- Physics regression and benchmark: `cargo run --release -p eph-sim --example ascent`. It must still
  reach ORBITING, and the "x real time" figure should not regress.
- Visual check without a human: `cargo run -p eph-app -- <scenario> [--autopilot --advance 60] [--map] --screenshot out.png --frames 30`,
  then look at the PNG. Write screenshots to the scratchpad, not the repo
  (docs/images holds only the README shots).

## Conventions
- Frames: Sun-centred J2000 ecliptic; vessel state relative to `vessel.ref_body`; vessel +Y = nose.
  The pad orientation is X north, Y up, Z east.
- Never put large coordinates on the GPU: subtract the camera position in f64 first.
- Depth is reverse-Z, infinite far plane: clear to 0, compare `Greater`.
- New physics needs a test and a row in the DESIGN.md model table.
- Keep `eph-sim` free of rendering crates.
- Libraries are recent (wgpu 30, egui 0.38, winit 0.30, glam 0.34). Check signatures in
  `~/.cargo/registry/src/*/<crate>-<ver>/` instead of relying on memory.
