//! # Fact::Member::Menus::Command: the command value of one expression
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Expression, &BBTreeMap) -> String`: a string literal's value;
//!   an identifier or static member resolved through `Consts` when known; else
//!   the expression's trimmed source text (`Source::Fn`).
//! - Refuses an unknown identifier or member by answering its source text
//!   (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - No general constant evaluation: only string literals, identifiers and
//!   static members resolve, and only from the supplied table.
//! - A static member's object part is read as its source text, trimmed.

/// A command value: a string literal's value, an identifier or static member
/// resolved through `Consts` when known, else the trimmed source text.
pub fn Fn(
	Text:&str,

	Expr:&Expression<'_>,

	Consts:&BBTreeMap<String, String>,
) -> String {
	match Expr {
		Expression::StringLiteral(Lit) => {
			Lit.value
				.as_str()
				.map(str::to_string)
				.unwrap_or_else(|| super::Source::Fn(Text, Expr))
		},

		Expression::Identifier(Ident) => {
			Consts
				.get(Ident.name.as_str())
				.cloned()
				.unwrap_or_else(|| super::Source::Fn(Text, Expr))
		},

		Expression::StaticMemberExpression(Member) => {
			let Span = Member.object.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			let Object = Text[Start..End].trim();

			Consts
				.get(&format!("{Object}.{}", Member.property.name.as_str()))
				.cloned()
				.unwrap_or_else(|| super::Source::Fn(Text, Expr))
		},

		_ => super::Source::Fn(Text, Expr),
	}
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
use Syntactic::TypeScript::Oxc::GetSpan;
