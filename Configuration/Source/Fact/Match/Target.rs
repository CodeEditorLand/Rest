//! # Facts::Match::Target: the call's type arguments and handler text
//!
//! ## What this is
//!
//! What a call hit carries beyond its key: the generic type arguments as
//! written (`Interface_Of`), the second argument's source text normalised and
//! capped at 160 chars (`Target_Of`), and the first `I[A-Z]...` identifier in
//! that text (`First_Service`).
//!
//! ## Why it exists
//!
//! The channel collector and the proxy collector read these three fields; they
//! are derived from one call the same way for every kind, so they live beside
//! the matcher and not in the collectors.
//!
//! ## What it refuses
//!
//! - A span past the source: clamped to the text length, never a panic.
//! - A missing type argument or second argument: empty string.
//! - A service-shaped identifier inside another identifier: `First_Service`
//!   only starts at a word boundary.

use oxc_ast::ast::CallExpression;
use oxc_span::GetSpan;

/// The generic type arguments of a call, as written without angle brackets.
pub fn Interface_Of(Text:&str, Call:&CallExpression<'_>) -> String {
	match &Call.type_arguments {
		Some(Params) => {
			let Span = Params.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			Text[Start..End]
				.trim_start_matches('<')
				.trim_end_matches('>')
				.trim()
				.to_string()
		},

		None => String::new(),
	}
}

/// The second argument's source text, whitespace-normalised and capped.
pub fn Target_Of(Text:&str, Call:&CallExpression<'_>) -> String {
	match Call.arguments.get(1) {
		Some(Arg) => {
			let Span = Arg.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			Text[Start..End]
				.split_whitespace()
				.collect::<Vec<_>>()
				.join(" ")
				.chars()
				.take(160)
				.collect()
		},

		None => String::new(),
	}
}

/// The first identifier that looks like a service interface (`I[A-Z]...`) in
/// the handler text, or empty.
pub fn First_Service(Target:&str) -> String {
	let Chars:Vec<char> = Target.chars().collect();

	let mut I = 0;

	while I < Chars.len() {
		let C = Chars[I];

		let Boundary =
			I == 0 || !(Chars[I - 1].is_alphanumeric() || Chars[I - 1] == '_');

		if C == 'I'
			&& Boundary
			&& I + 1 < Chars.len()
			&& Chars[I + 1].is_ascii_uppercase()
		{
			let mut J = I + 1;

			while J < Chars.len()
				&& (Chars[J].is_alphanumeric() || Chars[J] == '_')
			{
				J += 1;
			}

			return Chars[I..J].iter().collect();
		}

		I += 1;
	}

	String::new()
}
