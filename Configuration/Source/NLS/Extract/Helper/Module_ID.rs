//! # NLS::Extract::Helper::Module_ID: the module id of one file
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Path>) -> String`: the module id of one file: its path
//!   relative to `Root`, with `/` separators and the script extension removed.
//!
//! ## Limits
//!
//! - A path that does not strip `Root` uses the path as given.

/// The module id of one file: its path relative to `Root`, with `/` separators
/// and the script extension removed.
pub(crate) fn Fn(Root: &Path, Path: &Path) -> String {
	let Relative = Path.strip_prefix(Root).unwrap_or(Path);

	let Text = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

	let Extension = crate::Classify::Extension::Fn(Path).unwrap_or("");

	match Syntactic::TypeScript::SourceType::Fn::Fn(Path) {
		Some(_) => {
			Text.strip_suffix(format!(".{Extension}").as_str())
				.unwrap_or(&Text)
				.to_string()
		},

		None => Text,
	}
}

use std::path::Path;
