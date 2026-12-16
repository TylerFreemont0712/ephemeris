# Ephemeris: design document

A living document. Update it whenever a decision changes.

## 1. Decisions so far

| Question | Decision |
|---|---|
| Audience | Personal project, not aimed at Steam. Polish where it's fun, not for a storefront |
| Setting | The **real solar system** at real scale (full detail comes later) |
| Difficulty | Hard. Real Δv budgets and real failure modes |
| Engine | **Our own**: Rust + wgpu + winit + egui. No third-party game engine |
| Language | Rust for everything (simulation and engine) |
| Platforms | Linux and Windows |
| Efficiency | Heavy maths in the background, cheap on the machine: fixed-step physics only where needed, adaptive integration on rails, everything f64 on the CPU and camera-relative f32 on the GPU |
| Weather | Yes, starting with winds aloft and gusts, growing into weather systems |
| Data | Solar system, parts, crafts and scenarios are TOML in `data/`, reloaded with F9 |
| Art | Procedural geometry for now; a Blender → glTF part pipeline is planned (`.claude/skills/blender-part-pipeline`) |

## 2. Architecture

```
┌─────────────── eph-app (the game) ───────────────┐
│ winit window/input → Game → scene::build → Gfx    │
│                         │           (wgpu passes) │
│                    hud::draw (egui)               │
└─────────────────────────┬────────────────────────┘
                          │ reads Telemetry, writes Controls
┌─────────────── eph-sim (physics) ────────────────┐
│ Simulation ── system (bodies on rails, rotation)  │
│   ├─ gravity (central + J2 + third bodies)        │
│   ├─ integrator (RK4 fixed, DOPRI5 adaptive)      │
│   ├─ vessel (parts, mass props, staging, Δv)      │
│   ├─ aero · heating · propulsion · weather        │
│   ├─ control (SAS) · autopilot (dev aid)          │
│   └─ telemetry (flat snapshot for any UI)         │
└───────────────────────────────────────────────────┘
```

**Rule:** `eph-sim` never depends on graphics. Anything you can test without a window
belongs there.

## 3. Frames, units, precision

* SI units everywhere, `f64` in the simulation.
* Root frame: the J2000 ecliptic, centred on the Sun. Each vessel stores its state relative
  to its **reference body** (the sphere-of-influence owner) in non-rotating axes, and is
  rebased when it crosses a sphere-of-influence boundary.
* Body-fixed frames rotate about each body's tilted spin axis (`axial_tilt`,
  `rotation_period`, `rotation_at_epoch`). Earth's prime meridian at epoch is GMST ≈ 280.46°.
* Vessel body frame: `+Y` is the nose. On the pad, X = north, Y = up, Z = east.
* Rendering uses a **floating origin**: positions are differenced from the camera in f64
  and only then cast to f32. Depth is reverse-Z with an infinite far plane.
* Planets are **ray-traced spheres** in a full-screen pass, so there's no mesh LOD and no
  cracks or jitter, and they stay round from the pad to Neptune. `|c|² − R²` is
  precomputed in f64 so ground-level intersections stay accurate.

## 4. Physics models (v0.1)

| Area | Model | Notes / next step |
|---|---|---|
| Gravity | Point mass + **J2**, plus tidal third-body terms from every body | Lagrange points and lunar perturbations appear naturally. Next: J3/J4 and per-body gravity fields |
| Planets | Keplerian rails, JPL Standish J2000 mean elements | Next: secular element rates; optional DE ephemerides |
| Integration | RK4 at a fixed 20 ms under physics. Adaptive Dormand–Prince 5(4) on rails, stepping to SOI and atmosphere boundaries | Next: symplectic option for very long coasts |
| Time warp | ≤ 4×: full physics. 10×–1,000,000×: on rails, translation only | Rails is blocked while thrusting or in the atmosphere, and drops automatically at the atmosphere edge |
| Atmosphere | US Standard Atmosphere 1976 to 86 km, then tabulated density to 1000 km | Mars and Venus use exponential placeholders |
| Weather | Zonal climatology (trades, westerlies, jet stream) + deterministic turbulence | Next: moving systems, launch-commit criteria, surface weather at sites |
| Aero | Per part: leading-face axial drag with transonic drag rise; slender-body + cross-flow normal force; fins; parachutes; rotation-induced damping | Centre of pressure and static margin come out of the geometry. Next: per-part Mach tables, wings and control surfaces, a spaceplane model |
| Heating | Sutton–Graves stagnation flux, radiative cooling, ablation; parts fail above max temperature | Next: per-part heat conduction, plasma blackout |
| Engines | Thrust and Isp vary linearly with ambient pressure; min throttle; limited ignitions; flameout | Next: ullage, spool-up, gimbal dynamics, failure model, separate oxidizer/fuel |
| Structure | Single rigid body; staging keeps the remaining structure continuous | Next: joint load calculation and structural failure (no wobble) |
| Contact | Sphere surface; crash tolerance per part; co-rotating landed state | Next: terrain heightmaps, landing legs |
| Control | Rate-limited PD SAS, directional modes | Next: RCS thrusters, maneuver nodes, burn timer |

## 5. Performance budget

* Physics tick: 20 ms of sim time and about 8 µs of CPU. The ascent benchmark runs at
  about 2,400× real time on one core.
* On rails, cost scales with orbital curvature rather than warp. A 10-day LEO propagation
  takes a few thousand force evaluations.
* GPU: one full-screen pass (16 view samples × 6 light samples of atmosphere, only where the
  ray hits an atmosphere), a handful of draw calls and the HUD. VSync is on by default.
* Measure before optimising: the HUD top bar shows frame time, sim time, ticks and rails evaluations.

## 6. Roadmap

1. **M0, foundation** ✅ physics core, own renderer, HUD, launch → orbit → reentry loop.
2. **M1, flight model depth**: maneuver nodes with burn timer, RCS, per-part Mach tables, structural loads, engine failures, ullage.
3. **M2, aircraft**: wings, control surfaces, airbreathing engines, landing gear, a runway scenario (the "decent aeronautic capabilities" goal).
4. **M3, vehicle editor**: build crafts in-game with CoM, CoL and CoT shown, writing craft TOML.
5. **M4, solar system detail**: terrain heightmaps, proper Mars/Venus atmospheres, the moons of Jupiter and Saturn, interplanetary transfer planning (porkchop plots).
6. **M5, weather systems**: moving fronts and storms, launch-commit rules, a weather radar view.
7. **M6, art pass**: Blender part models (glTF), PBR materials, clouds, city lights, plumes.
8. **Later**: multiple vessels, debris and docking, life support, career/science, mod loading.

## 7. Open questions (to decide later)

* Real solar-system epoch: always J2000, or pick a start date per scenario (and use DE440)?
* Should high warp ever allow low thrust (ion engines), as Principia does?
* Save files: TOML (human-editable) or binary (fast)?
* How punishing should failures be: per-part destruction with debris, or whole-vessel loss as now?
