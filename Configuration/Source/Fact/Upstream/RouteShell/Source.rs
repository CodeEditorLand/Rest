//! # Fact::Upstream::RouteShell::Source: the upstream pointers and catalog read
//!
//! ## Contract
//!
//! - `Pointer` is the Sky file this collector reads.
//! - `CatalogPointer` is Wind's route catalog.
//! - `Resolve` resolves a relative path.
//! - `Catalog` reads the route catalog into an id-to-shell map.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Catalog;

pub mod CatalogPointer;

pub mod Pointer;

pub mod Resolve;
