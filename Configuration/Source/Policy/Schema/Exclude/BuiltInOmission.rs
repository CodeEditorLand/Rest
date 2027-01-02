//! # Policy::Schema::Exclude::BuiltInOmission: typed shipping decision for each omitted upstream built-in
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing BuiltInOmission row type.
//! - `ImplKind`: the Kind implementation (Columns and Validate).
//! - `Containers::Fn`: wraps the rows as typed `Common::Notice::Container<Struct>` rows.
//!
//! ## Limits
//!
//! - In-memory typed projection only; the owning Rest module remains the authoritative table.

pub mod Containers;

pub mod ImplKind;

pub mod Kind;
