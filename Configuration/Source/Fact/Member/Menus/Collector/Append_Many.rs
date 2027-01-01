//! # Fact::Member::Menus::Collector::Append_Many: read one `appendMenuItems` call
//!
//! ## Contract
//!
//! - `Append_Many(&mut self, <Call>)`: reads the array argument (argument 1
//!   when it is an array, else argument 0) and records one row per element at
//!   the call's line.
//!
//! ## Limits
//!
//! - A call whose argument is not an array literal yields no rows.

impl<'a, 'c> MenusCollectorRow<'a, 'c> {
	/// Read one `appendMenuItems(items)` call: argument 1 when it is an array
	/// (a leading menu id), else argument 0.
	pub(super) fn Append_Many(&mut self, Call: &CallExpression<'a>) {
		let Array = match Call.arguments.get(1) {
			Some(Argument::ArrayExpression(One)) => Some(One),

			_ => {
				match Call.arguments.get(0) {
					Some(Argument::ArrayExpression(One)) => Some(One),

					_ => None,
				}
			},
		};

		let Some(Array) = Array else {
			return;
		};

		let Line = self.Lines.Line(Call.span.start);

		self.Append_Array(Array, Line);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, CallExpression};

use super::MenusCollectorRow;
