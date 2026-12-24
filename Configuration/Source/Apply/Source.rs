//! # Apply::Source: whether a file is a source module

use std::path::Path;

/// Whether a file is a source module rather than a binary artifact.
pub(super) fn Fn(Path:&Path) -> bool {
	match R!(Extension(Path)) {
		Some(Each) => {
			match Each {
				"js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" => true,

				_ => false,
			}
		},

		None => false,
	}
}
