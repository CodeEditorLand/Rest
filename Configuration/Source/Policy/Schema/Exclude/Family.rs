//! # Policy::Schema::Exclude::Family: one exclusion family transcribed from upstream ESBuild/Exclude tables
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing Family row type.
//! - `ImplKind`: the Kind implementation (Columns and Validate).
//! - `Preset::Struct`: the Rest slot preset.
//! - `Containers::Fn`: wraps the rows as typed `Common::Notice::Container<Struct>` rows.
//!
//! ## Limits
//!
//! - In-memory typed projection only; the owning Rest module remains the authoritative table.

pub mod Containers;

pub mod ImplKind;

pub mod Kind;

pub mod Preset;
