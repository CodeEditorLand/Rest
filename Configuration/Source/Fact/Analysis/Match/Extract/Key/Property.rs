//! # Fact::Analysis::Match::Extract::Key::Property: the object properties named `Wanted`
//!
//! ## Contract
//!
//! - `Fn(&CallExpression, <Index>, <Wanted>) -> Vec<&ObjectProperty>`: every
//!   object-literal property at argument `<Index>` whose static identifier key
//!   equals `<Wanted>`, in declaration order.
//! - Refuses a missing or non-object argument with an empty list (mechanism:
//!   `match`), and skips a property whose key is not a static identifier
//!   (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Keeps every duplicate of the same key, so a caller decides which one
//!   resolves.
//! - Does not evaluate computed keys or spread elements.

/// Every object property at one argument index named `Wanted`.
pub fn Fn<'a>(
	Call: &'a CallExpression<'a>,

	Index: usize,

	Wanted: &str,
) -> Vec<&'a ObjectProperty<'a>> {
	let mut Out: Vec<&'a ObjectProperty<'a>> = Vec::new();

	let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(Index)
	else {
		return Out;
	};

	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		if (match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		}) != Wanted
		{
			continue;
		}

		Out.push(Prop_One);
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	ObjectProperty,
	ObjectPropertyKind,
	PropertyKey,
};
