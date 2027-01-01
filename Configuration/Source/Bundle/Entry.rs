//! # Bundle::Entry: one file in a bundle
//!
//! ## Contract
//!
//! - `BundleEntryRow`: one bundle file (`Source`, `ModuleName`, `IsEntry`).
//! - `Struct::Fn(impl Into<String>) -> Self`: a dependency, with `IsEntry =
//!   false`.
//! - `Struct::Root(impl Into<String>) -> Self`: an entry point, with `IsEntry =
//!   true`.
//! - `Struct::With(self, impl Into<String>) -> Self`: sets `ModuleName`.
//! - `MUST` keep `IsEntry` the single spelling of "entry": `Root` is the only
//!   constructor that sets it (mechanism: constructor pair).
//!
//! ## Limits
//!
//! - It does not check that `Source` exists on disk; the builder skips a
//!   missing entry when building.

pub mod New;

pub mod Root;

pub mod With;

/// One file in a bundle.
#[derive(Debug, Clone)]
pub struct BundleEntryRow {

	/// The path to the source file.
	pub Source: String,

	/// The module name the file exports under.
	pub ModuleName: Option<String>,

	/// Whether the file is an entry point.
	pub IsEntry: bool,
}
