//! # Policy::Schema::Packaging: packaging policy tables: module prune patterns, prebuilt platform names and lean deltas
//!
//! ## Contract
//!
//! - `ModulePrune`: path patterns a placed package never needs at runtime.
//! - `ModulePlatform`: platform directory names a prebuilt package can ship.
//! - `LeanDelta`: named lean deltas: optional packages a variant may drop by feature name.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod LeanDelta;

pub mod ModulePlatform;

pub mod ModulePrune;
