//! # Fact::Upstream::Contribution::Projection::Store: store-facing read, write and freshness checks
//!
//! ## Contract
//!
//! - Declares the leaves: `Read_Routes` (read typed route rows),
//!   `Refuse_Errors` (refuse error findings), `Write` (derive once and write
//!   both artifacts) and `Check` (refuse stale committed artifacts without
//!   writing).
//!
//! ## Limits
//!
//! - Store and artifact IO only; derivation and rendering live in `Projection`.

pub mod Check;

pub mod Read_Routes;

pub mod Refuse_Errors;

pub mod Write;
