//! # Policy::Schema::Rewrite::OwnedModule: tree-relative modules the resource rewrites own (live-watch recompile map)
//!
//! ## Contract
//!
//! - `Kind::Struct`: the `Common::Notice::Kind` subject; `Body` is the existing OwnedModule row type.
//! - `ImplKind`: the Kind implementation (Columns and Validate).
//! - `Containers::Fn`: wraps the rows as typed `Common::Notice::Container<Struct>` rows.
//! - `Of::Fn`: tree-relative modules owned by one rewrite family.
//!
//! ## Limits
//!
//! - In-memory typed projection only; the owning Rest module remains the authoritative table.

pub mod Containers;

pub mod ImplKind;

pub mod Kind;

pub mod Of;
