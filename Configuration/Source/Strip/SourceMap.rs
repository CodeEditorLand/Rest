//! # Strip::SourceMap: remove a dangling source-map comment
//!
//! ## Contract
//!
//! - `Fn(Text: &str, MapExists: bool) -> Option<String>`: when no map exists
//!   beside the module, removes a trailing source-map comment and returns the
//!   remaining text with one trailing newline; `None` when the comment is
//!   absent or the map exists.
//! - Recognises both the `//#`/`//@` line spellings and the `/*#`/`/*@ ... */`
//!   block spellings, with or without leading indentation, on the last
//!   non-blank line (mechanism: trimmed last line matched against the four
//!   prefixes).
//! - `MUST` preserve every byte before the comment line and normalise only the
//!   final newline (mechanism: `format!("{Before}\n")`).
//!
//! ## Limits
//!
//! - A comment is not a node: only a trailing comment on its own line is
//!   recognised; a comment followed by code is left alone.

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

	let Trimmed = Text.trim_end_matches(['\n', '\r']);

	let Last = Trimmed.rfind('\n').map(|Each| Each + 1).unwrap_or(0);

	let Line = Trimmed[Last..].trim();

	let Prefix = [
		"//# sourceMappingURL=",
		"//@ sourceMappingURL=",
		"/*# sourceMappingURL=",
		"/*@ sourceMappingURL=",
	];

	match Prefix.iter().any(|Each| Line.starts_with(*Each))
		&& (Line.starts_with("//") || Line.ends_with("*/"))
	{
		true => {
			Some(format!(
				"{}\n",
				Trimmed[..Last].trim_end_matches(['\n', '\r'])
			))
		},

		false => None,
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;

use crate::Patch;

#[cfg(test)]
mod Tests;
