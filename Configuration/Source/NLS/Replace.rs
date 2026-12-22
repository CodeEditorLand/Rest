//! # NLS::Replace: inline the translations a source asks for
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`: replaces
//!   every `(?:nls\.)?localize("key", ...)` call whose key is in `<Bundle>`
//!   with `'value'`, and every `(?:nls\.)?localize2("key", "original", ...)`
//!   call whose key is in `<Bundle>` with `{ value: 'value', original:
//!   'original' }`; an unknown key keeps its original call text.
//! - `MUST` perform the replacement in one `replace_all` pass over one pattern
//!   (mechanism: `Regex::replace_all`).
//! - `MUST` escape backslashes, single quotes and line terminators in a stored
//!   value (and in the original message of `localize2`) so the emitted
//!   single-quoted literal parses (mechanism: `Escape`).
//! - Refuses a missing key as an empty string: returns the original match
//!   (mechanism: `match` on `Bundle.get`).
//!
//! ## Limits
//!
//! - Matches text with a regular expression, not the syntax tree; it can match
//!   inside a comment or string and only understands the pattern's call shape.
//! - Only the string-literal call shape is rewritten: the `{ key, comment }`
//!   object form the compiler emits is left as written, trailing arguments
//!   that are not string literals are not matched, and a matched call's
//!   arguments are dropped by the replacement.
//! - `localize2`'s `original` is the call's second literal argument, not that
//!   argument formatted with the call's trailing arguments.
//!
//! Because: an inlined build ships the strings instead of the loader, and an
//! unknown key must stay exactly as written; `localize2` returns the
//! `{ value, original }` shape the runtime expects, so replacing it with a bare
//! string would change its type.

use bbtree::unsync::BBTreeMap;
use regex::Regex;

/// Replace every known localization call with its translated value.
///
/// # Panics
///
/// Panics if the built-in `localize` pattern fails to compile.
pub fn Fn(Source:&str, Bundle:&BBTreeMap<String, String>) -> String {
	let Pattern = Regex::new(
		r#"(?:nls\.)?(localize2?)\s*\(\s*['"]([^'"]+)['"](?:\s*,\s*['"]([^'"]*)['"])?(?:\s*,\s*['"][^'"]*['"])*\s*\)"#,
	)
	.expect("localize pattern");

	Pattern
		.replace_all(Source, |Capture:&regex::Captures| {
			match Bundle.get(&Capture[2]) {
				Some(Value) => {
					match &Capture[1] {
						"localize2" => {
							let Original = Capture
								.get(3)
								.map(|Each| Each.as_str())
								.unwrap_or(Value.as_str());

							format!(
								"{{ value: '{}', original: '{}' }}",
								Escape(Value),
								Escape(Original)
							)
						},

						_ => format!("'{}'", Escape(Value)),
					}
				},

				None => Capture[0].to_string(),
			}
		})
		.into_owned()
}

/// Escape a value for a single-quoted JavaScript string literal.
fn Escape(Value:&str) -> String {
	let mut Out = Hosted::Text::Builder::New();

	for Each in Value.chars() {
		match Each {
			'\\' => {
				Out.Text("\\\\");
			},

			'\'' => {
				Out.Text("\\'");
			},

			'\n' => {
				Out.Text("\\n");
			},

			'\r' => {
				Out.Text("\\r");
			},

			'\t' => {
				Out.Text("\\t");
			},

			'\u{2028}' => {
				Out.Text("\\u2028");
			},

			'\u{2029}' => {
				Out.Text("\\u2029");
			},

			_ => {
				Out.Char(Each);
			},
		}
	}

	Out.Finish()
}
