//! # Extension::Manifest::Found: one extension as the manifest records it
//!
//! ## Contract
//!
//! - `ManifestFound`: one extension as the manifest records it - `ID`, `Path`,
//!   `Normalized` and `Builtin`.
//!
//! ## Limits
//!
//! - It is private to the `Extension::Manifest` module tree.

/// One extension as the manifest records it.
pub(super) struct ManifestFound {
	/// The extension id (`<publisher>.<name>`).
	pub(super) ID: String,

	/// The extension directory path.
	pub(super) Path: String,

	/// The shared `Hosted::ExtensionManifest::Projection::Normalized::Fn`
	/// projection (`Land.ExtensionManifest/1`: identity, entries, metadata,
	/// activation events and contribution rows) for Cocoon and Mountain.
	pub(super) Normalized: Value,

	/// True when the extension came from the built-in tree (the placed
	/// product tree) rather than a user root.
	pub(super) Builtin: bool,
}

use serde_json::Value;
