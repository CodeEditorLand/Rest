//! # Policy::Schema::Packaging::LeanDelta: named lean deltas: optional packages a variant may drop by feature name
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing LeanDelta row type.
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
