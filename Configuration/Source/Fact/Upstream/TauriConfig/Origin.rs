//! # Fact::Upstream::TauriConfig::Origin: the first line naming one quoted key
//!
//! ## Contract
//!
//! - `Fn(<Cache>, <Text>, <Key>) -> String`: the `<Pointer>:<line>` origin of
//!   the first line in `<Text>` containing the quoted key, or line 1 when the
//!   key is absent.
//! - `MUST` memoise the first line per key in `<Cache>`: the line scan runs
//!   once per distinct key, not once per row (mechanism: `Cache`).
//!
//! ## Limits
//!
//! - Locates origins by text search, not a span-tracking parser: a duplicated
//!   key name resolves to its first occurrence, and an array element shares the
//!   enclosing key's line.
//! - The cache is per text; a caller must not reuse one across texts.

/// The `<file>:<line>` origin of the first line containing the quoted key.
pub fn Fn(Cache: &mut BBTreeMap<String, u32>, Text: &str, Key: &str) -> String {
	let Line = match Cache.get(Key) {
		Some(Line) => *Line,

		None => {
			let Needle = format!("\"{Key}\"");

			let Line = Text
				.lines()
				.position(|Each| Each.contains(&Needle))
				.map(|Index| Index + 1)
				.unwrap_or(1) as u32;

			let _ = Cache.insert(Key.to_string(), Line);

			Line
		},
	};

	format!("{}:{Line}", super::Pointer::Const)
}

use bbtree::unsync::BBTreeMap;
