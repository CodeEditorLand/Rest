//! # NLS::Replace: inline the translations a source asks for
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`: replaces
//!   every `(?:nls\.)?localize2?("key", ...)` call whose key is in `<Bundle>`
//!   with `'value'`; an unknown key keeps its original call text.
//! - `MUST` perform the replacement in one `replace_all` pass over one pattern
//!   (mechanism: `Regex::replace_all`).
//! - Refuses a missing key as an empty string: returns the original match
//!   (mechanism: `match` on `Bundle.get`).
//!
//! ## Limits
//!
//! - Matches text with a regular expression, not the syntax tree; it can match
//!   inside a comment or string and only understands the pattern's call shape.
//! - Does not escape quotes or backslashes in stored values; it always emits a
//!   single-quoted literal.
//!
//! Because: an inlined build ships the strings instead of the loader, and an
//! unknown key must stay exactly as written.

use bbtree::unsync::BBTreeMap;
use regex::Regex;

/// Replace every known localization call with its translated value.
///
/// # Panics
///
/// Panics if the built-in `localize` pattern fails to compile.
pub fn Fn(Source:&str, Bundle:&BBTreeMap<String, String>) -> String {
	let Pattern = Regex::new(
		r#"(?:nls\.)?localize2?\s*\(\s*['"]([^'"]+)['"](?:\s*,\s*['"][^'"]*['"])*\s*\)"#,
	)
	.expect("localize pattern");

	Pattern
		.replace_all(Source, |Capture:&regex::Captures| {
			match Bundle.get(&Capture[1]) {
				Some(Value) => format!("'{}'", Value),

				None => Capture[0].to_string(),
			}
		})
		.into_owned()
}
