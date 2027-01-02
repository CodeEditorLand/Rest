//! # Policy::Schema::Test::Suite: one upstream extension-host test suite invocation
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing Suite row type.
//! - `ImplKind`: the Kind implementation (Columns and Validate).
//! - `Preset::Struct`: the Rest slot preset.
//! - `Containers::Fn`: wraps the rows as typed `Common::Notice::Container<Struct>` rows.
//!
//! ## Limits
//!
//! - In-memory typed projection only; the owning Rest module remains the authoritative table.
//! - Gated by the `TestStage` feature.

pub mod Containers;

pub mod ImplKind;

pub mod Kind;

pub mod Preset;
