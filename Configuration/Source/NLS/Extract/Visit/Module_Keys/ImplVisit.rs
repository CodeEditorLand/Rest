//! # NLS::Extract::Visit::Module_Keys::ImplVisit: collect keys and messages
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records the key and default message of
//!   every `localize`/`localize2` call in source order, keeping repeats.
//!
//! ## Limits
//!
//! - A call whose key or message is not a literal is skipped.

impl<'a> Visit<'a> for Collector {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee::Fn(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					let Key = It.arguments.first().and_then(Key_Of::Fn);

					let Message = It.arguments.get(1).and_then(Literal::Fn);

					if let (Some(Key), Some(Message)) = (Key, Message) {
						self.Keys.push(Key);

						self.Messages.push(Message);
					}
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

use oxc_ast::ast::CallExpression;
use oxc_ast_visit::{Visit, walk};

use super::Struct as Collector;
use super::super::super::Parse::Callee;
use super::super::super::Parse::Key_Of;
use super::super::super::Parse::Literal;
