//! The backend's side of checking a solution: which exercise, who waits, which runner.
//! Executing code is the runner's work (module `check`); nothing here ever does.

pub mod harness;
mod json;
mod judge;
mod line;
mod model;
mod ports;
mod service;
mod trace;

pub use json::Json;
pub use judge::*;
pub use line::*;
pub use model::*;
pub use ports::*;
pub use service::*;
pub use trace::*;
