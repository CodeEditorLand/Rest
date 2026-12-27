//! # Fact::Analysis::Match::Extract::Argument::Value: one call argument resolved to a key
//!
//! ## Contract
//!
//! - `Fn(<Text>, &CallExpression, <Index>, &BBTreeMap) -> Option<String>`:
//!   argument `<Index>` resolved as a string literal, an identifier through
//!   `Consts`, or a static member `Object.Property` through `Consts` (the key
//!   `Object.Property` in the table).
//! - Refuses a missing argument or a value not in `Consts` with `None`
//!   (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - No general constant evaluation: only literals, identifiers and static
//!   members resolve, and only from the supplied `Consts` table.
//! - Does not trim or resolve the object part of a static member beyond its
//!   source span.

/// One call argument resolved to a string key.
pub fn Fn(
	Text:&str,

	Call:&CallExpression<'_>,

	Index:usize,

	Consts:&bbtree::unsync::BBTreeMap<String, String>,
) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => {
			One.value.as_str().map(str::to_string)
		},

		Some(Argument::Identifier(Ident)) => {
			Consts.get(Ident.name.as_str()).cloned()
		},

		Some(Argument::StaticMemberExpression(Member)) => {
			let Span = Member.object.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			let Object = Text[Start..End].trim();

			Consts
				.get(&format!("{Object}.{}", Member.property.name.as_str()))
				.cloned()
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, CallExpression};
use Syntactic::TypeScript::Oxc::GetSpan;
