//! # Policy::Schema::Test::Carry: one verbatim extension fixture copied from <Dependency> to <Target>
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing Carry row type.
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
