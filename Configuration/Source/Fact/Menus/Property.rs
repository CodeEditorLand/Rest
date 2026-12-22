//! # Fact::Menus::Property: the value of one named static property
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

use oxc_ast::ast::{
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
};

/// The value expression of one static identifier property on an object.
pub fn Fn<'b, 'a>(
	Object:&'b ObjectExpression<'a>,

	Wanted:&str,
) -> Option<&'b Expression<'a>> {
	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		let Name = match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		};

		if Name == Wanted {
			return Some(&Prop_One.value);
		}
	}

	None
}
