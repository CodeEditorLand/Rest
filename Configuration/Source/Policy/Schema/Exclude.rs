//! # Policy::Schema::Exclude: exclusion policy tables: built-in omission decisions and exclusion families
//!
//! ## Contract
//!
//! - `BuiltInOmission`: typed shipping decision for each omitted upstream built-in.
//! - `Family`: one exclusion family transcribed from upstream ESBuild/Exclude tables.
//!
//! ## Limits
//!
//! - Each family declares its own `Kind`, `ImplKind`, `Preset` and `Containers` leaves.

pub mod BuiltInOmission;

pub mod Family;
