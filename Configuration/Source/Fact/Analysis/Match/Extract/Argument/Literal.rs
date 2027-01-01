//! # Fact::Analysis::Match::Extract::Argument::Literal: the string literal at one argument
//!
//! ## Contract
//!
//! - `Fn(&CallExpression, <Index>) -> Option<String>`: the string literal at
//!   argument position `<Index>` of a call.
//! - Refuses a missing argument or a non-literal argument with `None`
//!   (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - Reads string literals only; a template literal, an identifier or a member
//!   expression answers `None`.
//! - Does not resolve constants or fold expressions.

/// The string literal at one argument index of a call.
pub fn Fn(Call: &CallExpression<'_>, Index: usize) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => {
			One.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, CallExpression};
