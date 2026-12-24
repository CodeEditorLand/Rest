//! # Modules::Package: one resolved package

use std::path::PathBuf;

/// One resolved package: its name and the directory it was found in.
pub(super) struct Struct {
	/// The package name as resolved from `node_modules`.
	pub(super) Name:String,

	/// The installed package directory.
	pub(super) Directory:PathBuf,
}
