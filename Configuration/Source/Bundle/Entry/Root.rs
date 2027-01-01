//! # Bundle::Entry::Root: an entry-point entry
//!
//! ## Contract
//!
//! - `Root(impl Into<String>) -> Self`: an entry point, with `IsEntry = true`.
//! - `MUST` keep `IsEntry` the single spelling of "entry": `Root` is the only
//!   constructor that sets it (mechanism: constructor pair).
//!
//! ## Limits
//!
//! - It does not check that `Source` exists on disk; the builder skips a
//!   missing entry when building.

impl BundleEntryRow {

	/// An entry point of the bundle.
	pub fn Root(Source: impl Into<String>) -> Self {
		Self { IsEntry: true, ModuleName: None, Source: Source.into() }
	}
}

use super::BundleEntryRow;
