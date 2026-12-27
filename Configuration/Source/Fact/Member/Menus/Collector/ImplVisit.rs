//! # Fact::Member::Menus::Collector::ImplVisit: dispatch menu call shapes
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: dispatches `appendMenuItem` and
//!   `appendMenuItems` calls to their readers.
//!
//! ## Limits
//!
//! - Any other callee is ignored.

impl<'a, 'c> Visit<'a> for Collector<'a, 'c> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Name) = crate::Fact::Analysis::Match::Callee::Fn(&It.callee)
		{
			match Name.as_str() {
				"appendMenuItem" => {
					self.Append_One(It);
				},

				"appendMenuItems" => {
					self.Append_Many(It);
				},

				_ => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::CallExpression;
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::Struct as Collector;
