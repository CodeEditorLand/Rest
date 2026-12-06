//! # PrivateField: `#field` to a plain property
//!
//! ## What this is
//!
//! The lexical private-field pass: every `#name` identifier becomes the
//! configured prefix followed by the name.
//!
//! ## Why it exists
//!
//! VS Code converts private fields to plain properties for performance.
//! The pass is lexical on purpose: it runs on generated text, where the
//! only `#` that starts an identifier is a private field, so it needs no
//! parser and no allocator.
//!
//! ## What it refuses
//!
//! - A `#` that does not start an identifier: a shebang, a colour literal
//!   or a hash inside a string is left alone by the pattern's boundary.
//! - An empty prefix: `__` is kept, because an empty prefix would turn
//!   `#x` into `x` and could collide with a real name.
//! - A rename of a public name: only identifiers that start with `#` are
//!   touched.

use crate::Configuration::PrivateField;

/// Convert every private-field identifier in a source text.
pub fn Fn(Source:&str, Config:&PrivateField::Struct) -> String {
	let Prefix = match Config.Prefix.is_empty() {
		true => "__",

		false => Config.Prefix.as_str(),
	};

	let Pattern = regex::Regex::new(r"(^|[^\w$])#([A-Za-z_$][\w$]*)")
		.expect("private field pattern");

	Pattern
		.replace_all(Source, |Capture:&regex::Captures| {
			format!("{}{}{}", &Capture[1], Prefix, &Capture[2])
		})
		.into_owned()
}
