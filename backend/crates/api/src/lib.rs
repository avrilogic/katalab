//! The contract in Rust: messages and Connect services generated from
//! `proto/` by build.rs. Nothing here is written by hand.

// Lints are for the protos (`buf lint`), not for generated code.
#[allow(clippy::all, dead_code, unused_imports, non_camel_case_types)]
mod generated {
    connectrpc::include_generated!();
}

/// What the runner takes from the app, and nobody else.
pub use generated::katalab::runner::v1 as runner;
pub use generated::katalab::v1;

/// The contract itself, as `buf` writes it.
pub const DESCRIPTORS: &[u8] = include_bytes!("../katalab.binpb");
