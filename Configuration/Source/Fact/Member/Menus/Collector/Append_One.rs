//! # Fact::Member::Menus::Collector::Append_One: read one `appendMenuItem` call
//!
//! ## Contract
//!
//! - `Append_One(&mut self, <Call>)`: reads the object at argument 1 and
//!   records one row at the call's line.
//!
//! ## Limits
//!
//! - A call whose argument 1 is not an object, or whose command is missing or
//!   empty, yields no row.

impl<'a, 'c> MenusCollectorRow<'a, 'c> {

	/// Read one `appendMenuItem(menuId, item)` call.
	pub(super) fn Append_One(&mut self, Call:&CallExpression<'a>) {
		let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(1)

		else {
			return;
		};

		let Some(Fields) = Fields_Of::Fn(self.Text, Object, self.Consts) else {
			return;
		};

		let Line = self.Lines.Line(Call.span.start);

		self.Push(Fields, Line);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, CallExpression};

use super::{super::Fields_Of, MenusCollectorRow};
