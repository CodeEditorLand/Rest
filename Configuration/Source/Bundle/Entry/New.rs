//! # Bundle::Entry::New: a dependency entry
//!
//! ## Contract
//!
//! - `Fn(impl Into<String>) -> Self`: a dependency, with `IsEntry = false`.
//! - `MUST` keep `IsEntry` the single spelling of "entry": `Root` is the only
//!   constructor that sets it (mechanism: constructor pair).
//!
//! ## Limits
//!
//! - It does not check that `Source` exists on disk; the builder skips a
//!   missing entry when building.

impl BundleEntryRow {

	/// A dependency of the bundle.
	pub fn Fn(Source: impl Into<String>) -> Self {
		Self { IsEntry: false, ModuleName: None, Source: Source.into() }
	}
}

use super::BundleEntryRow;
