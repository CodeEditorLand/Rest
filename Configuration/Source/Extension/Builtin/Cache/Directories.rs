//! # Extension::Builtin::Cache::Directories: cache lookup order
//!
//! ## Contract
//!
//! - `Fn() -> Vec<PathBuf>`: `LandBuiltinExtensionCache` when non-empty, then
//!   `../../Target/Cache/BuiltinExtension` relative to the `Element/Rest`
//!   working directory, then `~/.fiddee/cache/extensions` and
//!   `~/.land/cache/extensions` when a home directory is available.
//!
//! ## Limits
//!
//! - Returns paths only; it does not create or probe them.
//! - The first directory is the write target; the rest are read-only fallbacks.

/// The cache directories in lookup order; the first is the write target.
pub fn Fn() -> Vec<PathBuf> {

	let mut Directories = Vec::new();

	if let Some(Override) = Hosted::Environment::Read::Os("LandBuiltinExtensionCache")
		.filter(|Each| !Each.is_empty())

	{
		Directories.push(PathBuf::from(Override));
	}

	Directories.push(
		PathBuf::from("../..")
			.join(Common::Profile::Layout::Build::BuiltinExtensionCacheDirectory::Const),
	);

	if let Some(Home) = Hosted::Environment::Read::Os("HOME")
		.or_else(|| Hosted::Environment::Read::Os("USERPROFILE"))

	{
		let Home = PathBuf::from(Home);

		Directories.push(
			Home.join(Common::Profile::Layout::Home::DataDirectory::Const)
				.join("cache")
				.join("extensions"),
		);

		Directories.push(Home.join(".land").join("cache").join("extensions"));
	}

	Directories
}

use std::path::PathBuf;
