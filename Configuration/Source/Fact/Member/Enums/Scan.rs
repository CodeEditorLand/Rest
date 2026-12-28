//! # Fact::Member::Enums::Scan: build the cross-file enum table
//!
//! ## Contract
//!
//! - `Fn(&[(&Path, &str)]) -> BBTreeMap<String, String>`: builds the cross-file
//!   enum table over candidate files' already-read text, parsing only text that
//!   mentions `enum ` and merging pairs with a later file winning on the same
//!   key.
//! - Refuses an unparseable file by contributing nothing (mechanism:
//!   diagnostics check).
//!
//! ## Limits
//!
//! - Never touches the filesystem; the caller owns the single read.
//! - Only string literal initializers are collected.

/// Build the enum table over the candidate files' already-read text: parses
/// only text that mentions `enum `, and merges every `Enum.Member -> value`
/// pair (a later file wins on the same key). Text that does not parse
/// contributes nothing.
pub fn Fn(
	Sources:&[(&std::path::Path, &str)],
) -> bbtree::unsync::BBTreeMap<String, String> {

	let mut Out:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	for &(Path, Text) in Sources {
		if !Text.contains("enum ") {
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
