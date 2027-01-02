//! # CLI::Run::Build::Watch::Root::Watched: whether a path matches a package's inputs
//!
//! ## Contract
//!
//! - `Fn(&Package, &Path) -> bool`: whether a changed path matches the
//!   package's `prepublishOnly` input globs (`!` negations win; matching uses
//!   `Exclude::Pattern::Matches`).
//!
//! ## Limits
//!
//! - A path outside the package directory never matches.

/// Whether `Path` matches `Package`'s turbo `prepublishOnly` inputs.
pub fn Fn(Package: &Package, Path: &Path) -> bool {
	let Ok(Relative) = Path.strip_prefix(&Package.Dir) else {
		return false;
	};

	let Text = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

	let Matches =
		|Pattern_Text: &str| Pattern::Matches::Fn(&Text, Pattern_Text);

	if Package
		.Inputs
		.iter()
		.filter_map(|Each| Each.strip_prefix('!'))
		.any(|Each| Matches(Each))
	{
		return false;
	}

	Package
		.Inputs
		.iter()
		.filter(|Each| !Each.starts_with('!'))
		.any(|Each| Matches(Each))
}

use std::path::Path;

use crate::Exclude::Pattern;
use super::Package::RootPackageRow as Package;
