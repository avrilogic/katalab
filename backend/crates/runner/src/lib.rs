//! Checks source texts in sandboxes. The backend calls it; docu/runner.md describes it.

// Handlers implement the generated traits with plain `async fn`, which refines the trait's
// `impl Future` return type. That is intended.
#![allow(refining_impl_trait)]
// For the many fields in docker/config.rs.
#![recursion_limit = "256"]

pub mod config;
pub mod docker;
pub mod rpc;
