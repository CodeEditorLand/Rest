//! # CLI::Run::Build::Watch::Root::Package: one turbo-owned workspace package
//!
//! ## Contract
//!
//! - `RootPackageRow`: one workspace package that declares a `prepublishOnly`
//!   script, carrying the `prepublishOnly` input globs read from `turbo.json`.
//!
//! ## Limits
//!
//! - It carries the name, directory and input globs only.

/// One workspace package that turbo's `prepublishOnly` task owns.
pub struct RootPackageRow {
	/// The package name from `package.json` (`@codeeditorland/sky`).
	pub Name: String,

	/// The package directory.
	pub Dir: PathBuf,

	/// The `tasks.prepublishOnly.inputs` globs from `turbo.json`.
	pub Inputs: Vec<String>,
}

use std::path::PathBuf;
