//! # Fact::Member::Menus::Property: the value of one named static property
//!
//! ## Contract
//!
//! - `Fn(&ObjectExpression, <Wanted>) -> Option<&Expression>`: the value
//!   expression of the first static identifier property named `<Wanted>` on the
//!   object.
//! - Refuses a missing property and a non-static key with `None` (mechanism:
//!   `match`/`continue`).
//!
//! ## Limits
//!
//! - Reads static identifier keys only; a quoted or computed key is skipped.
//! - The first matching property wins when the name repeats.

/// The value expression of one static identifier property on an object.
pub fn Fn<'b, 'a>(
	Object: &'b ObjectExpression<'a>,

	Wanted: &str,
) -> Option<&'b Expression<'a>> {
	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		if (match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		}) == Wanted
		{
			return Some(&Prop_One.value);
		}
	}

	None
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
};
