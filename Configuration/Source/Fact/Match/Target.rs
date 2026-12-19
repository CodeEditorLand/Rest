//! # Fact::Match::Target: the call's type arguments and handler text
//!
//! ## Contract
//!
//! - `Interface_Of(&str, &CallExpression) -> String`: the generic type
//!   arguments as written without angle brackets, or empty.
//! - `Target_Of(&str, &CallExpression) -> String`: the second argument's source
//!   text, whitespace-normalised and capped at 160 chars, or empty.
//! - `First_Service(<Target>) -> String`: the first `I[A-Z]...` identifier in
//!   the handler text, or empty.
//! - `MUST` clamp spans to the text length and never panic on a span past the
//!   source (mechanism: `.min(Text.len())`).
//! - Refuses a missing type argument or second argument with an empty string,
//!   and a service-shaped identifier inside another identifier by requiring a
//!   word boundary (mechanism: `Option`/boundary check).
//!
//! ## Limits
//!
//! - `Interface_Of` only strips outer angle brackets; it does not parse the
//!   type argument list.
//! - `First_Service` matches only `I` followed by an ASCII uppercase letter and
//!   word characters.
//!
//! Because: the channel and proxy collectors read these three fields, and they
//! are derived the same way for every kind, so they live beside the matcher.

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
