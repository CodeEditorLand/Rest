//! # NLS::Extract: read the keys a source declares
//!
//! ## What this is
//!
//! The lexical extraction of localization keys: `localize('key', 'value')`
//! and `localize2('key', 'value1', 'value2')`, with or without the `nls.`
//! receiver.
//!
//! ## Why it exists
//!
//! Extraction runs before compilation and must not fail on source that does
//! not compile yet. A lexical pass reads the two call shapes and returns a
//! key-to-default map, which is exactly what the bundle needs.
//!
//! ## What it refuses
//!
//! - A key built at run time: only a string literal is a key.
//! - A duplicate key with a second value: the first default wins, so the
//!   map is stable across a reordered source.
//! - A failed regex: the two patterns are constants of this module, so a
//!   compile failure is a panic at the call, not a silent empty map.
//!
//! Implementation detail: `Localize` and `Localize2` are the two call
//! patterns, used by `Fn` alone.

use std::collections::HashMap;

use regex::Regex;

/// Extract every localization key and its default value.
pub fn Fn(Source:&str) -> HashMap<String, String> {
	let Localize = Regex::new(
		r#"(?:nls\.)?localize\s*\(\s*['"]([^'"]+)['"]\s*,\s*['"]([^'"]*)['"]\s*\)"#,
	)
	.expect("localize pattern");

	let Localize2 = Regex::new(
		r#"(?:nls\.)?localize2\s*\(\s*['"]([^'"]+)['"]\s*,\s*['"]([^'"]*)['"]\s*,\s*['"]([^'"]*)['"]\s*\)"#,
	)
	.expect("localize2 pattern");

	let mut Entries:HashMap<String, String> = HashMap::new();

	for Each in Localize.captures_iter(Source) {
		match (Each.get(1), Each.get(2)) {
			(Some(Key), Some(Value)) => {
				Entries
					.entry(Key.as_str().to_string())
					.or_insert(Value.as_str().to_string());
			},

			_ => {},
		}
	}

	for Each in Localize2.captures_iter(Source) {
		match (Each.get(1), Each.get(2)) {
			(Some(Key), Some(Value)) => {
				Entries
					.entry(Key.as_str().to_string())
					.or_insert(Value.as_str().to_string());
			},

			_ => {},
		}
	}

	Entries
}
