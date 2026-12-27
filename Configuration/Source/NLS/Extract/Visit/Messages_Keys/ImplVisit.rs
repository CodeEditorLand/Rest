//! # NLS::Extract::Visit::Messages_Keys::ImplVisit: collect default messages
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records the default message of every keyed
//!   `localize`/`localize2` call in source order.
//!
//! ## Limits
//!
//! - A call without a string-literal default is skipped.

impl<'a> Visit<'a> for Collector {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee::Fn(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					if match It.arguments.first() {
						Some(First) => {
							match First {
								Argument::StringLiteral(_)
								| Argument::NumericLiteral(_) => true,

								Argument::ObjectExpression(_) => {
									Key_Of::Fn(First).is_some()
								},

								_ => false,
							}
						},

						None => false,
					} {
						if let Some(Message) =
							It.arguments.get(1).and_then(Literal::Fn)
						{
							self.Entries.push(Message);
						}
					}
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, CallExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::{
	super::super::Parse::{Callee, Key_Of, Literal},
	Struct as Collector,
};
