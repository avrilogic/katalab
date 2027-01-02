//! The concept map: what a member did, and how well they master each concept because of it.
//! Levels are never stored; [`map`] computes them from the actions every time
//! (specs/008-for-you).

/// What the variants of an enum are called in the database and in texts.
macro_rules! names {
    ($of:ident { $($one:ident = $name:literal),+ $(,)? }) => {
        impl $of {
            pub const ALL: &[$of] = &[$($of::$one),+];

            pub fn as_str(self) -> &'static str {
                match self { $($of::$one => $name),+ }
            }

            pub fn parse(name: &str) -> Option<$of> {
                match name { $($name => Some($of::$one),)+ _ => None }
            }
        }
    };
}

mod day;
mod level;
mod ports;
mod profile;
mod review;
mod service;
mod streak;
mod today;

pub use day::*;
pub use level::*;
pub use ports::*;
pub use profile::*;
pub use review::*;
pub use service::*;
pub use streak::*;
pub use today::*;

#[cfg(test)]
mod tests;
