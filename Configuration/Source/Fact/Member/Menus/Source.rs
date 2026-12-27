//! # Fact::Member::Menus::Source: the trimmed source text of one expression
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Expression) -> String`: the expression's source span from
//!   `<Text>`, trimmed; the span is clamped to the text length (mechanism:
//!   `.min(Text.len())`).
//! - Refuses nothing: a span past the text answers its tail.
//!
//! ## Limits
//!
//! - Returns the source as written, not a resolved value.
//! - A zero-length span answers an empty string.

/// The trimmed source text of one expression.
pub fn Fn(Text:&str, Expr:&Expression<'_>) -> String {
	let Span = Expr.span();

	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len()).max(Start);

	Text[Start..End].trim().to_string()
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
use Syntactic::TypeScript::Oxc::GetSpan;
