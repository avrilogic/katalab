//! Answers questions about an exercise with a language model: what can be asked, what a
//! model is told, what it may cost. What a model says is the text of a stranger; nothing
//! here acts on it.

mod admin;
mod catalogue;
mod design;
mod kinds;
mod model;
mod money;
mod parts;
mod picture;
mod ports;
mod prompt;
mod service;
#[cfg(test)]
mod tests;
mod text;

pub use admin::*;
pub use catalogue::*;
pub use design::*;
pub use kinds::*;
pub use model::*;
pub use money::*;
pub use parts::*;
pub use picture::*;
pub use ports::*;
pub use prompt::*;
pub use service::*;
