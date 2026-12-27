//! # Fact::Analysis::Match::Extract::Properties: the object properties of one argument
//!
//! ## Contract
//!
//! - `Fn(<Text>, &CallExpression, <Index>) -> Vec<(String, String)>`: the
//!   object-literal properties at argument `<Index>` as `(name, value)`, using
//!   a string literal's value or the trimmed source text of any other value.
//! - Refuses a missing or non-object argument with an empty list (mechanism:
//!   `match`), and skips a property whose key is not a static identifier
//!   (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Only static identifier keys are recognised; computed and quoted keys are
//!   skipped.
//! - Does not resolve constants: a non-literal value is its source text.

/// The object-literal properties of one call argument as `(name, text)`.
pub fn Fn(
	Text:&str,

	Call:&CallExpression<'_>,

	Index:usize,
) -> Vec<(String, String)> {
	let mut Out:Vec<(String, String)> = Vec::new();

	let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(Index)
	else {
		return Out;
	};

	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		Out.push((
			(match &Prop_One.key {
				PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

				_ => continue,
			})
			.to_string(),
			match &Prop_One.value {
				Expression::StringLiteral(Lit) => {
					R!(Lit.value.as_str() |> Map(str::to_string) |> Default)
				},

				Other => {
					let Span = Other.span();

					let Start = (Span.start as usize).min(Text.len());

					let End = (Span.end as usize).min(Text.len()).max(Start);

					Text[Start..End].trim().to_string()
				},
			},
		));
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
use Syntactic::TypeScript::Oxc::GetSpan;
