//! # Rewrite::Shapes::Webview::ServiceWorker::Find_Anchor: find one service-worker anchor in `Text`, tolerating the whitespace, quote and trailing-comma differences Prettier and upstream reformatting produce

/// Find one service-worker anchor in `Text`, tolerating the whitespace, quote
/// and trailing-comma differences Prettier introduces in the `.md` asset and
/// upstream reformatting can produce in the emitted HTML.
///
/// - Any run of whitespace in `Anchor` matches zero or more whitespace
///   characters (`\s*`), so a wrapped anchor matches an unwrapped upstream
///   statement and vice versa.
/// - Single and double quotes are interchangeable.
/// - A comma before a closing `)`, `]` or `}` is optional.
///
/// Everything else is matched literally; a renamed identifier or changed
/// string still returns `None`.
pub(crate) fn Fn(Text: &str, Anchor: &str) -> Option<(usize, usize)> {
	let Pattern = Pattern_Of(Anchor);

	let Compiled = Hosted::Regex::Cache::Fn(&Pattern).ok()?;

	let Found = Compiled.find(Text)?;

	Some((Found.start(), Found.end()))
}

/// Build the tolerant regex pattern for one anchor.
fn Pattern_Of(Anchor: &str) -> String {
	let Chars: Vec<char> = Anchor.chars().collect();

	let mut Pattern = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		match Char {
			Char if Char.is_whitespace() => {
				while Index < Chars.len() && Chars[Index].is_whitespace() {
					Index += 1;
				}

				// Optional so a line break in the anchor does not require
				// whitespace that upstream omitted (or vice versa).
				Pattern.push_str(r"\s*");
			},

			'\'' | '"' => {
				Pattern.push_str("['\"]");

				Index += 1;
			},

			',' => {
				let mut Next = Index + 1;

				while Next < Chars.len() && Chars[Next].is_whitespace() {
					Next += 1;
				}

				match Chars.get(Next) {
					Some(')') | Some(']') | Some('}') => {
						// Prettier may add or drop a trailing comma before a
						// closing delimiter; the closing branch emits the
						// optional comma.
						Index = Next;
					},

					_ => {
						Pattern.push_str(r",\s*");

						Index += 1;
					},
				}
			},

			')' | ']' | '}' => {
				Pattern.push_str(r"\s*,?\s*");

				Pattern.push_str(&regex::escape(&Char.to_string()));

				Pattern.push_str(r"\s*");

				Index += 1;
			},

			'(' | '[' | '{' | ';' | '=' | '+' | '-' | '*' | '/' | '&' | '|'
			| '!' | '?' | ':' => {
				Pattern.push_str(&regex::escape(&Char.to_string()));

				Pattern.push_str(r"\s*");

				Index += 1;
			},

			_ => {
				Pattern.push_str(&regex::escape(&Char.to_string()));

				Index += 1;
			},
		}
	}

	Pattern
}
