//! # Fact::Upstream::Contribution::Text: small source-text scanners
//!
//! ## Contract
//!
//! - `Skip(Text, Index) -> Option<usize>`: when `Index` starts a string,
//!   template literal or comment, returns the index just past it.
//! - `Matching(Text, Open) -> Option<usize>`: the index of the `}` matching the
//!   `{` at `Open`, skipping strings and comments.
//! - `Line(Text, Index) -> u64`: the 1-based line of `Index`.
//! - `Consts(Text) -> BBTreeMap<String, String>`: same-file `const NAME =
//!   '...'` string literals.
//! - Refuses malformed or unterminated text with `None`/empty results.
//!
//! ## Limits
//!
//! - Not a full TypeScript parser: templates with `${}` are skipped as one
//!   literal; computed configuration property keys are resolved by
//!   `Contribution::Symbols`, not by these small scanners.

/// Skip one string, template literal or comment starting at `Index`.
pub fn Skip(Text: &str, Index: usize) -> Option<usize> {
	let Bytes = Text.as_bytes();

	let Byte = *Bytes.get(Index)?;

	match Byte {
		b'\'' | b'"' => {
			let mut At = Index + 1;

			while At < Bytes.len() {
				if Bytes[At] == b'\\' {
					At += 2;

					continue;
				}

				if Bytes[At] == Byte {
					return Some(At + 1);
				}

				At += 1;
			}

			Some(Bytes.len())
		},

		b'`' => {
			let mut At = Index + 1;

			while At < Bytes.len() {
				if Bytes[At] == b'\\' {
					At += 2;

					continue;
				}

				if Bytes[At] == b'`' {
					return Some(At + 1);
				}

				At += 1;
			}

			Some(Bytes.len())
		},

		b'/' if Bytes.get(Index + 1) == Some(&b'/') => {
			let mut At = Index + 2;

			while At < Bytes.len() && Bytes[At] != b'\n' {
				At += 1;
			}

			Some(At)
		},

		b'/' if Bytes.get(Index + 1) == Some(&b'*') => {
			let mut At = Index + 2;

			while At + 1 < Bytes.len() {
				if Bytes[At] == b'*' && Bytes[At + 1] == b'/' {
					return Some(At + 2);
				}

				At += 1;
			}

			Some(Bytes.len())
		},

		_ => None,
	}
}

/// The index of the `}` matching the `{` at `Open`.
pub fn Matching(Text: &str, Open: usize) -> Option<usize> {
	let Bytes = Text.as_bytes();

	let mut Depth = 0isize;

	let mut At = Open;

	while At < Bytes.len() {
		if let Some(Next) = Skip(Text, At) {
			At = Next;

			continue;
		}

		match Bytes[At] {
			b'{' => Depth += 1,

			b'}' => {
				Depth -= 1;

				if Depth == 0 {
					return Some(At);
				}
			},

			_ => {},
		}

		At += 1;
	}

	None
}

/// The 1-based line of `Index`.
pub fn Line(Text: &str, Index: usize) -> u64 {
	Text[..Index.min(Text.len())].bytes().filter(|Each| *Each == b'\n').count()
		as u64
		+ 1
}

/// Same-file simple `const NAME = '...'` string literals.
pub fn Consts(Text: &str) -> BBTreeMap<String, String> {
	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	let Ok(Pattern) = Hosted::Regex::Cache::Fn(
		r#"(?:export\s+)?const\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*(?::[^=]+)?=\s*['"]([^'"]+)['"]"#,
	) else {
		return Out;
	};

	for Captures in Pattern.captures_iter(Text) {
		if let (Some(Name), Some(Value)) = (Captures.get(1), Captures.get(2)) {
			Out.insert(Name.as_str().to_string(), Value.as_str().to_string());
		}
	}

	Out
}

fn Read_String(Text: &str, At: usize) -> Option<(String, usize)> {
	let Bytes = Text.as_bytes();

	let Quote = *Bytes.get(At)?;

	if Quote != b'\'' && Quote != b'"' {
		return None;
	}

	let mut End = At + 1;

	while End < Bytes.len() {
		if Bytes[End] == b'\\' {
			End += 2;

			continue;
		}

		if Bytes[End] == Quote {
			return Some((Text[At + 1..End].to_string(), End + 1));
		}

		End += 1;
	}

	None
}

fn Skip_Whitespace(Text: &str, At: usize) -> usize {
	let Bytes = Text.as_bytes();

	let mut Index = At;

	while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
		Index += 1;
	}

	Index
}

/// Read one string literal at `At`, for callers that need the value only.
pub fn String_At(Text: &str, At: usize) -> Option<(String, usize)> {
	Read_String(Text, At)
}

/// Skip whitespace from `At`.
pub fn Whitespace(Text: &str, At: usize) -> usize { Skip_Whitespace(Text, At) }

use bbtree::unsync::BBTreeMap;
