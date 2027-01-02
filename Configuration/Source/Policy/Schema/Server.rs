//! # Policy::Schema::Server: server policy tables: service tokens and gate exclusions
//!
//! ## Contract
//!
//! - `Service`: server service tokens the whole-tree apply pass may materialise.
//! - `Exclude`: path fragments the server compile skips.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod Exclude;

pub mod Service;
