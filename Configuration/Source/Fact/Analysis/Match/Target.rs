//! # Fact::Analysis::Match::Target: the call's handler text
//!
//! ## Contract
//!
//! - Declares the target leaves: `Interface` (the generic type arguments as
//!   written) and `Service` (the first service-shaped identifier in the handler
//!   text).
//! - `Fn(<Text>, &CallExpression) -> String`: the second argument's source
//!   text, whitespace-normalised and capped at 160 chars, or empty.
//! - `MUST` clamp spans to the text length and never panic on a span past the
//!   source (mechanism: `.min(Text.len())`).
//! - Refuses a missing second argument with an empty string (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not resolve the second argument: it is the source text as written.
//! - Nothing else at this level: the leaves own the interface and service
//!   extraction.
//!
//! Because: the channel and proxy collectors read these three fields, and they
//! are derived the same way for every kind, so they live beside the matcher.

pub mod Interface;

pub mod Service;

/// The second argument's source text, whitespace-normalised and capped.
pub fn Fn(Text:&str, Call:&CallExpression<'_>) -> String {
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

use Syntactic::TypeScript::Oxc::Ast::ast::CallExpression;
use Syntactic::TypeScript::Oxc::GetSpan;
