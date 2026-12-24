//! # Fact::Upstream::RouteShell::CatalogPointer: Wind's route catalog path
//!
//! ## Contract
//!
//! - `Const: &str`: the Land-relative path
//!   `Element/Wind/Source/Configuration/RouteCatalog.ts`, searched for above
//!   the Sky file to derive the `Desktop` column.
//! - `MUST` name the real file: the catalog read fails with `Err` when no
//!   ancestor holds it.
//!
//! ## Limits
//!
//! - Does not check that the file exists; `Catalog::Fn` searches ancestors and
//!   refuses when none has it.

/// The Land-relative path of Wind's route catalog used for `Desktop`.
pub const Const:&str = "Element/Wind/Source/Configuration/RouteCatalog.ts";
