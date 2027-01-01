//! # Fact::Member::Consts::Scan: build the cross-file constant table
//!
//! ## Contract
//!
//! - `Fn(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the cross-file
//!   constant table over candidate files' already-read text, parsing only text
//!   that mentions `const ` and a quoted string; a later file wins on the same
//!   key.
//! - Refuses an unparseable file by contributing nothing.
//!
//! ## Limits
//!
//! - Never touches the filesystem; the caller owns the single read.
//! - No constant evaluation.

/// Build the constant table over the candidate files' already-read text:
/// parses only text that mentions `const ` and a quoted string, and merges
/// every `NAME -> value` pair (a later file wins on the same key).
pub fn Fn(
	Sources:&[(&std::path::Path, &str)],
) -> bbtree::unsync::BBTreeMap<String, String> {

	let mut Out:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	for &(Path, Text) in Sources {
		if !Text.contains("const ")

			|| (!Text.contains("'") && !Text.contains("\""))

		{
			continue;
		}

		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,

			Text,

			&Path.to_string_lossy(),
		);

		if !Parsed.diagnostics.is_empty() {
			continue;
		}

		for (Key, Value) in From::Fn(&Parsed.program) {
			Out.insert(Key, Value);
		}
	}

	Out
}

use super::From;
