//! # Modules::Package: one resolved package

/// One resolved package: its name and the directory it was found in.
pub(super) struct ModulesPackageRow {
	/// The package name as resolved from `node_modules`.
	pub(super) Name: String,

	/// The installed package directory.
	pub(super) Directory: PathBuf,
}

use std::path::PathBuf;
