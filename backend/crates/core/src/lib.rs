//! The core: one module for each part of the business, with its rules, its use
//! cases and its ports. No SQL, no HTTP, no protobuf, no clock
//! (constitution, principle II). Modules know the kernel and nobody else.

pub mod account;
pub mod check;
pub mod course;
pub mod kernel;
pub mod live;
pub mod practice;
pub mod report;
pub mod run;
pub mod tutor;
