//! # NLS::Extract::Visit::Keys::ImplVisit: collect key-default pairs
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records the key and default of every
//!   `localize`/`localize2` call; the first default wins for a duplicate key.
//!
//! ## Limits
//!
//! - A call whose key or default is not a literal is skipped.

impl<'a> Visit<'a> for Collector {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee::Fn(&It.callee) {
			Some(Name) => {
				if Name == "localize" || Name == "localize2" {
					let Key = It
						.arguments
						.first()
						.and_then(Key_Of::Fn)
						.map(|Each| Each.As_str().to_string());

					let Value = It.arguments.get(1).and_then(Literal::Fn);

					match (Key, Value) {
						(Some(Key), Some(Value)) => {
							self.Entries.entry(Key).or_insert(Value);
						},

						_ => {},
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
