//! # Test::Build::Extension::Plan::Output_Relative: the output path relative to a compile output root
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<String>`: `.ts`/`.tsx` -> `.js`, `.mts` -> `.mjs`, `.cts` -> `.cjs`; unsupported extensions are refused.
//!
//! ## Limits
//!
//! - Pure path mapping; no filesystem access.

/// The output path relative to a compile output root.
pub(super) fn Fn(Relative: &str) -> Option<String> {
	let Compiled =
		match Path::new(Relative).extension().and_then(|Each| Each.to_str())? {
			"ts" | "tsx" => "js",

			"mts" => "mjs",

			"cts" => "cjs",

			_ => {
				return None;
			},
		};

	Some(
		Path::new(Relative)
			.with_extension(Compiled)
			.to_string_lossy()
			.replace('\\', "/"),
	)
}

use std::path::Path;
