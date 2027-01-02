//! Signs people in: accounts, passwords, sessions.
//!
//! An account has no states, so there is no aggregate here, only use cases
//! and a store (constitution, principle II).

mod connection;
mod gone;
mod idp;
mod keeper;
mod model;
mod moving;
mod news;
mod ports;
mod register;
mod rules;
mod service;
mod signing_in;
mod throttle;
mod way;

#[cfg(test)]
mod tests;

pub use gone::GONE_A_DAY;
pub use keeper::Roster;
pub use model::*;
pub use ports::*;
pub use register::{GUEST_LENGTH, PROOF_LENGTH};
pub use service::*;
