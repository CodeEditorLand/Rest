//! # Extension::Manifest::Found: one extension as the manifest records it
//!
//! ## Contract
//!
//! - `Struct`: one extension as the manifest records it - `ID`, `Path`,
//!   `Manifest`, `Normalized` and `Builtin`.
//!
//! ## Limits
//!
//! - It is private to the `Extension::Manifest` module tree.

/// One extension as the manifest records it.
pub(super) struct Struct {
	/// The extension id (`<publisher>.<name>`).
	pub(super) ID:String,

	/// The extension directory path.
	pub(super) Path:String,

	/// The parsed `package.json` with NLS placeholders resolved.
	pub(super) Manifest:Value,

	/// The shared `Hosted::ExtensionManifest::Normalized` projection
	/// (identity, activation events, contribution rows) for Cocoon and
	/// Mountain.
	pub(super) Normalized:Value,

	/// True when the extension came from the built-in tree (the placed
	/// product tree) rather than a user root.
	pub(super) Builtin:bool,
}

use serde_json::Value;
