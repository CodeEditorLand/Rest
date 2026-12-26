//! # Strip::SourceMap

/// Remove a trailing source-map comment when the sibling map is absent.
///
/// Returns `None` when the comment is absent or the map exists.
pub fn Fn(Text:&str, MapExists:bool) -> Option<String> {

	match MapExists {
		true => {
			return None;
		},

		false => {},
	}

	let Trimmed = Text.trim_end_matches('\n');

	let Last = Trimmed.rfind('\n').map(|Each| Each + 1).unwrap_or(0);

	let Line = &Trimmed[Last..];

	match Line.starts_with("//# sourceMappingURL=")

		|| Line.starts_with("//@ sourceMappingURL=")

	{
		true => Some(format!("{}\n", Trimmed[..Last].trim_end_matches('\n'))),

		false => None,
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::Statement;

use crate::Patch;
