//! # NLS::Replace: inline the translations a source asks for
//!
//! ## What this is
//!
//! The build-time replacement: every `localize`/`localize2` call whose key
//! is in the bundle becomes the translated string literal.
//!
//! ## Why it exists
//!
//! An inlined build ships the strings instead of the loader. The
//! replacement has to be one pass over one pattern so the same source
//! always produces the same output, and a key that is not in the bundle is
//! left exactly as it was.
//!
//! ## What it refuses
//!
//! - A missing key: the call is preserved, never replaced with an empty
//!   string.
//! - A second pass: one `replace_all` over one pattern.
//! - An escaping guess: the value is inserted as it is stored; escaping is
//!   the generator's job, and this pass runs on text that already parsed.

use std::collections::HashMap;

use regex::Regex;

/// Replace every known localization call with its translated value.
pub fn Fn(Source:&str, Bundle:&HashMap<String, String>) -> String {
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
