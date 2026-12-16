//! # eph-sim
//!
//! The flight-physics core of Ephemeris. Everything in here is:
//!
//! * **double precision** (`f64`) and in **SI units** (m, kg, s, N, K, Pa, rad),
//! * **engine-independent** — no windowing, rendering or input code, so it can be
//!   unit-tested, benchmarked and run headless,
//! * **deterministic** for a given sequence of inputs and time steps.
//!
//! ## Frames
//! * The root inertial frame is the J2000 ecliptic frame centred on the root body (the Sun):
//!   `+X` towards the vernal equinox, `+Z` towards ecliptic north.
//! * A vessel's state is stored relative to its *reference body* (the body whose sphere of
//!   influence it is in), in non-rotating axes parallel to the root frame.
//! * Vessel body frame: `+Y` is the nose (thrust axis), `+Z` the "belly"/heading reference,
//!   `+X = Y × Z`. On the launch pad `X = north, Y = up, Z = east`.
//! * Time is seconds since the J2000 epoch.

pub mod aero;
pub mod atmosphere;
pub mod autopilot;
pub mod control;
pub mod data;
pub mod gravity;
pub mod heating;
pub mod integrator;
pub mod math;
pub mod orbit;
pub mod parts;
pub mod propulsion;
pub mod sim;
pub mod system;
pub mod telemetry;
pub mod vessel;
pub mod weather;

pub use sim::Simulation;
