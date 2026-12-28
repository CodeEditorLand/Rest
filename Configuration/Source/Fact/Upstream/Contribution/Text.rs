//! # Fact::Upstream::Contribution::Text: small source-text scanners
//!
//! ## Contract
//!
//! - `Skip(Text, Index) -> Option<usize>`: when `Index` starts a string,
//!   template literal or comment, returns the index just past it.
//! - `Matching(Text, Open) -> Option<usize>`: the index of the `}` matching the
//!   `{` at `Open`, skipping strings and comments.
//! - `Line(Text, Index) -> u64`: the 1-based line of `Index`.
//! - `Consts(Text) -> HashMap<String, String>`: same-file `const NAME = '...'`
//!   string literals.
//! - `Top_Keys(Text, Open, Consts) -> Vec<(String, usize, String)>`: the
//!   top-level `properties` keys of the object at `Open` as `(key, index,
//!   type)`, where `type` is the first string literal of the property's `type`
//!   field (empty when absent).
//! - Refuses malformed or unterminated text with `None`/empty results.
//!
//! ## Limits
//!
//! - Not a full TypeScript parser: templates with `${}` are skipped as one
//!   literal, and only same-file simple constants resolve.

use std::collections::HashMap;

use regex::Regex;

/// Skip one string, template literal or comment starting at `Index`.
pub fn Skip(Text:&str, Index:usize) -> Option<usize> {

	let Bytes = Text.as_bytes();

	let Byte = *Bytes.get(Index)?;

	match Byte {
		b'\'' | b'"' => {
			let Quote = Byte;

			let mut At = Index + 1;

			while At < Bytes.len() {
				if Bytes[At] == b'\\' {
					At += 2;

					continue;
				}

				if Bytes[At] == Quote {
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
pub fn Matching(Text:&str, Open:usize) -> Option<usize> {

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
pub fn Line(Text:&str, Index:usize) -> u64 {

	Text[..Index.min(Text.len())].bytes().filter(|Each| *Each == b'\n').count()

		as u64
		+ 1
}

/// Same-file simple `const NAME = '...'` string literals.
pub fn Consts(Text:&str) -> HashMap<String, String> {

	let mut Out:HashMap<String, String> = HashMap::new();

	let Ok(Pattern) = Regex::new(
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

fn Read_String(Text:&str, At:usize) -> Option<(String, usize)> {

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

fn Skip_Whitespace(Text:&str, At:usize) -> usize {

	let Bytes = Text.as_bytes();

	let mut Index = At;

	while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
		Index += 1;
	}

	Index
}

/// Top-level keys of a `properties` object at `Open`.
pub fn Top_Keys(
	Text:&str,

	Open:usize,

	Consts:&HashMap<String, String>,
) -> Vec<(String, usize, String)> {

	let Some(Close) = Matching(Text, Open) else {
		return Vec::new();
	};

	let Bytes = Text.as_bytes();

	let Type_Pattern =
		Regex::new(r#"type\s*:\s*(?:\[\s*)?['"]([^'"]+)['"]"#).ok();

	let mut Out:Vec<(String, usize, String)> = Vec::new();

	let mut At = Open + 1;

	let mut Expect = true;

	let mut Depth = 0isize;

	while At < Close {
		let Byte = Bytes[At];

		if Depth == 0
			&& Expect
			&& (Byte == b'\'' || Byte == b'"' || Byte == b'[')

		{
			let Key = match Byte {
				b'\'' | b'"' => {
					Read_String(Text, At).map(|(Key, End)| (Key, End))
				},

				b'[' => {
					let Some(End) = Text[At + 1..Close].find(']') else {
						break;
					};

					let Inner = Text[At + 1..At + 1 + End].trim();

					Consts
						.get(Inner)
						.map(|Value| (Value.clone(), At + 1 + End + 1))
				},

				_ => None,
			};

			if let Some((Key, End)) = Key {
				let After = Skip_Whitespace(Text, End);

				if Bytes.get(After) == Some(&b':') {
					let mut Type = String::new();

					let Value_Start = Skip_Whitespace(Text, After + 1);

					if Bytes.get(Value_Start) == Some(&b'{') {
						if let Some(Value_End) = Matching(Text, Value_Start) {
							let Slice =
								&Text[Value_Start..Value_End.min(Close)];

							if let Some(Pattern) = &Type_Pattern {
								if let Some(Captures) = Pattern.captures(Slice)

								{
									if let Some(First) = Captures.get(1) {
										Type = First.as_str().to_string();
									}
								}
							}
						}
					}

					Out.push((Key, At, Type));
				}

				Expect = false;

				At = After;

				continue;
			}

			Expect = false;
		}

		if let Some(Next) = Skip(Text, At) {
			At = Next;

			continue;
		}

		if Byte == b'{' || Byte == b'(' || Byte == b'[' {
			Depth += 1;

			At += 1;

			continue;
		}

		if Byte == b'}' || Byte == b')' || Byte == b']' {
			Depth -= 1;

			At += 1;

			continue;
		}

		if Depth == 0 && Byte == b',' {
			Expect = true;
		}

		At += 1;
	}

	Out
}

/// Read one string literal at `At`, for callers that need the value only.
pub fn String_At(Text:&str, At:usize) -> Option<(String, usize)> {

	Read_String(Text, At)
}

/// Skip whitespace from `At`.
pub fn Whitespace(Text:&str, At:usize) -> usize { Skip_Whitespace(Text, At) }
