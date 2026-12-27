//! # Artifact::Copy::Excluded: whether a relative path is excluded
//!
//! ## Contract
//!
//! - `Fn(&Path, &[String]) -> bool`: whether a relative path carries a declared
//!   exclusion.
//! - Three forms: `*.ext` matches a file name ending in `.ext`; `name/` matches
//!   any path segment equal to `name`; anything else is a substring of the
//!   slash-normalised relative path.
//!
//! ## Limits
//!
//! - Exclusions are declared patterns, not glob expressions.

/// Whether a relative path carries a declared exclusion.
///
/// Three forms: `*.ext` matches a file name ending in `.ext`; `name/` matches
/// any path segment equal to `name`; anything else is a substring of the
/// slash-normalised relative path.
pub(super) fn Fn(Relative:&Path, Patterns:&[String]) -> bool {
	let Text = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

	Patterns.iter().any(|Each| {
		if Each.is_empty() {
			return false;
		}

		if let Some(Extension) = Each.strip_prefix("*.") {
			return Relative.file_name().is_some_and(|Name| {
				Name.to_string_lossy().ends_with(&format!(".{Extension}"))
			});
		}

		if let Some(Segment) = Each.strip_suffix('/') {
			return Relative
				.components()
				.any(|Part| Part.as_os_str() == Segment);
		}

		Text.contains(Each.as_str())
	})
}

use std::path::Path;
