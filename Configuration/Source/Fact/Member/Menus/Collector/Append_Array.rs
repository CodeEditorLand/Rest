//! # Fact::Member::Menus::Collector::Append_Array: read one menu item array
//!
//! ## Contract
//!
//! - `Append_Array(&mut self, <Array>, <Line>)`: reads each `{ id, item }`
//!   element of one menu item array and records one row per item.
//!
//! ## Limits
//!
//! - Non-object elements and elements without an `item` object or `command` are
//!   skipped.

impl<'a, 'c> MenusCollectorRow<'a, 'c> {

	/// Read each `{ id, item }` element of one menu item array.
	pub(super) fn Append_Array(
		&mut self,

		Array:&ArrayExpression<'a>,

		Line:u32,
	) {
		for Element in &Array.elements {
			let ArrayExpressionElement::ObjectExpression(Entry) = Element
			else {
				continue;
			};

			let Some(Expression::ObjectExpression(Item)) =
				Property::Fn(Entry, "item")

			else {
				continue;
			};

			let Some(Fields) = Fields_Of::Fn(self.Text, Item, self.Consts)

			else {
				continue;
			};

			self.Push(Fields, Line);
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ArrayExpression,
	ArrayExpressionElement,
	Expression,
};

use super::{
	super::{Fields_Of, Property},
	MenusCollectorRow,
};
