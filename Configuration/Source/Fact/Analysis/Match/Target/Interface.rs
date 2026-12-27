//! # Fact::Analysis::Match::Target::Interface: the call's generic type arguments
//!
//! ## Contract
//!
//! - `Fn(<Text>, &CallExpression) -> String`: the call's generic type
//!   arguments as written, without the surrounding angle brackets, or empty.
//! - `MUST` clamp spans to the text length and never panic on a span past the
//!   source (mechanism: `.min(Text.len())`).
//! - Refuses a call without type arguments with an empty string (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not resolve or normalise the type arguments: they are the source
//!   text as written.

use Syntactic::TypeScript::Oxc::Ast::ast::CallExpression;
use Syntactic::TypeScript::Oxc::GetSpan;

/// The generic type arguments of a call, as written without angle brackets.
pub fn Fn(Text:&str, Call:&CallExpression<'_>) -> String {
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
