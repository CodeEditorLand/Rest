//! # Fact::Declaration::Channels::Initializer: a handler identifier's same-file initializer
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Name>) -> Option<String>`: resolves a bare identifier handler
//!   (`encryptionChannel`) to its `const` or `let` initializer in the same
//!   file, whitespace-normalised and capped at 160 chars.
//! - Refuses an empty or non-identifier name, and an identifier with no
//!   `const`/`let` initializer, with `None` (mechanism: `match`/loop
//!   fallthrough).
//!
//! ## Limits
//!
//! - Reads `const ` then `let ` by text search, not an AST: a shadowed name
//!   resolves to the first declaration in the file.
//! - Stops at a top-level `;` or an unmatched closing bracket; a multi-line
//!   initializer is joined with single spaces.

/// Resolve a bare identifier handler (`encryptionChannel`) to its `const` or
/// `let` initializer in the same file, whitespace-normalised and capped at
/// 160 chars.
pub fn Fn(Text: &str, Name: &str) -> Option<String> {
	if Name.is_empty() {
		return None;
	}

	if !Name
		.chars()
		.all(|Each| Each.is_ascii_alphanumeric() || Each == '_' || Each == '$')
	{
		return None;
	}

	for Keyword in ["const ", "let "] {
		let Needle = format!("{Keyword}{Name} =");

		let At = R!(Let_Some(Text.find(&Needle), At, {
			continue;
		}));

		let Rest = &Text[At + Needle.len()..];

		let mut Depth: i32 = 0;

		let mut End = Rest.len();

		for (Index, Char) in Rest.char_indices() {
			match Char {
				'(' | '{' | '[' => Depth += 1,

				')' | '}' | ']' => {
					Depth -= 1;

					if Depth < 0 {
						End = Index;

						break;
					}
				},

				';' if Depth == 0 => {
					End = Index;

					break;
				},

				_ => {},
			}
		}

		let Resolved =
			Rest[..End].split_whitespace().collect::<Vec<_>>().join(" ");

		if !Resolved.is_empty() {
			return Some(Resolved.chars().take(160).collect());
		}
	}

	None
}
