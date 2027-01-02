//! # Policy::Schema::Test::Package: one upstream test-only package and the modules that need it
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing Package row type.
//! - `ImplKind`: the Kind implementation (Columns and Validate).
//! - `Preset::Struct`: the Rest slot preset.
//! - `Containers::Fn`: wraps the rows as typed `Common::Notice::Container<Struct>` rows.
//! - `Extension::Fn` with `ExtensionPreset::Struct`: the extension-lane test package projection.
//!
//! ## Limits
//!
//! - In-memory typed projection only; the owning Rest module remains the authoritative table.
//! - Gated by the `TestStage` feature.

pub mod Containers;

pub mod Extension;

pub mod ExtensionPreset;

pub mod ImplKind;

pub mod Kind;

pub mod Preset;
