//! # Modules::Exclusions: what a placed package never needs at runtime
//!
//! ## Contract
//!
//! - `Fn(Package: &str) -> Vec<String>`: the declared `Prune` patterns plus the
//!   prebuild directories of every platform but the host's.
//! - `Matches(<relative path>, <patterns>) -> bool`: whether one relative path
//!   carries a declared exclusion; `*.ext` matches a file name suffix, `name/`
//!   matches any path segment named `name`, and anything else is a substring of
//!   the slash-normalised relative path. Placement copy and the cache
//!   fingerprint both call this one matcher.
//! - A TypeScript compiler distribution (`typescript` or any `@typescript/*`
//!   package) keeps its `*.d.ts` files: its `lib/lib.*.d.ts` declarations are
//!   runtime compiler data loaded by language servers, not compile-time-only
//!   typings for the package's JavaScript API.
//!
//! ## Limits
//!
//! - Exclusions are declared patterns, not glob expressions.

use std::path::Path;

/// Whether `Package` is a TypeScript compiler distribution whose declaration
/// files are runtime data (`lib.*.d.ts`, default libraries).
fn Keeps_Declarations(Package: &str) -> bool {
	Package == "typescript" || Package.starts_with("@typescript/")
}

/// What a placed package never needs at runtime: the declared `Prune`
/// patterns plus the prebuild directories of every platform but the host's.
/// TypeScript compiler distributions keep their `*.d.ts` library files.
pub fn Fn(Package: &str) -> Vec<String> {
	let Host = Host_Platform();

	let mut Patterns: Vec<String> = Prune
		.iter()
		.filter(|(Pattern, _)| {
			!(Keeps_Declarations(Package) && *Pattern == "*.d.ts")
		})
		.map(|(Pattern, _)| Pattern.to_string())
		.collect();

	for Platform in Platforms {
		if *Platform != Host.as_str() {
			Patterns.push(format!("{Platform}/"));
		}
	}

	Patterns
}

/// Whether a relative path carries one of the declared exclusion patterns.
///
/// Three forms: `*.ext` matches a file name ending in `.ext`; `name/` matches
/// any path segment equal to `name`; anything else is a substring of the
/// slash-normalised relative path.
pub(crate) fn Matches(Relative: &Path, Patterns: &[String]) -> bool {
	let Text = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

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

use super::{
	Host_Platform::Fn as Host_Platform,
	Platforms::Const as Platforms,
	Prune::Const as Prune,
};
