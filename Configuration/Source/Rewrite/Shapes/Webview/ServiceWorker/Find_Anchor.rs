//! # Rewrite::Shapes::Webview::ServiceWorker::Find_Anchor

/// Find one service-worker anchor in `Text`, tolerating the whitespace, quote
/// and trailing-comma differences Prettier introduces in the `.md` asset.
pub(crate) fn Fn(Text:&str, Anchor:&str) -> Option<(usize, usize)> {

	let Chars:Vec<char> = Anchor.chars().collect();

	let mut Pattern = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		match Char {
			Char if Char.is_whitespace() => {
				while Index < Chars.len() && Chars[Index].is_whitespace() {
					Index += 1;
				}

				Pattern.push_str(r"\s+");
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

	let Compiled = Regex::new(&Pattern).ok()?;

	let Found = Compiled.find(Text)?;

	Some((Found.start(), Found.end()))
}

use regex::Regex;
