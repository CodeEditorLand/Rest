//! # Extension::Catalog::Outcome: the rows one derivation produced
//!
//! ## Contract
//!
//! - `CatalogOutcomeRow`: the derived extension `Rows`, contribution
//!   `Surfaces`, `Scanned` directory count and `Skipped` manifest count.
//!
//! ## Limits
//!
//! - It records coverage counts only.

/// The rows one derivation produced and the coverage of the pass.
pub struct CatalogOutcomeRow {
	/// One row per pinned extension directory with a manifest.
	pub Rows: Vec<Store::Interface::Extension::Type>,

	/// One surface per `contributes` entry across the manifests.
	pub Surfaces: Vec<Store::Inventory::Surface::Type>,

	/// Directories examined under the extensions root.
	pub Scanned: usize,

	/// Directories skipped (no manifest, unreadable or unparseable).
	pub Skipped: usize,
}
