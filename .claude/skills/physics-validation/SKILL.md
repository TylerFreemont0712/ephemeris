---
name: physics-validation
description: Checklist for changing or adding Ephemeris physics (gravity, aero, heating, engines, atmosphere, weather, integrators) without breaking realism or performance. Use whenever crates/eph-sim changes behaviour.
---

# Physics change checklist

1. **Units and frames.** SI, f64. State which frame each vector is in, in the doc comment.
2. **Cite the model** in the module docs (for example Sutton–Graves, USSA-76 or Standish elements) with
   its valid range.
3. **Unit test** against a known value, such as a textbook number or an analytic solution (energy
   conservation, rocket equation, a standard-atmosphere table row).
4. **Regression**: `cargo test --workspace`. `sim::tests::default_rocket_reaches_orbit` must pass.
   If it fails because the game got legitimately harder, retune `data/` with the user
   rather than weakening physics silently.
5. **Benchmark**: `cargo run --release -p eph-sim --example ascent`. Compare the "x real time"
   figure and max-Q / max-g against the previous run, and mention big changes.
6. **Visual check** if it affects flight: run the game with `--autopilot --advance <t> --screenshot`
   and look at the HUD numbers.
7. Update the model table in `docs/DESIGN.md`.
