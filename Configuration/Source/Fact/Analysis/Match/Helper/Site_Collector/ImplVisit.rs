//! # Fact::Analysis::Match::Helper::Site_Collector::ImplVisit: record helper call sites
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: for a call to a known helper, records its
//!   line and each argument resolved through `Extract::Argument::Value::Fn`.
//!
//! ## Limits
//!
//! - Only a bare identifier callee that names a helper is recorded.

impl<'a> Visit<'a> for Collector<'_> {

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match crate::Fact::Analysis::Match::Callee::Fn(&It.callee) {
			Some(Callee) => {
				if self.Params.contains_key(&Callee) {
					let Args:Vec<Option<String>> = (0..It.arguments.len())
						.map(|Index| {
							crate::Fact::Analysis::Match::Extract::Argument::Value::Fn(
								self.Text,

								It,

								Index,

								self.Consts,
							)
						})
						.collect();

					let Line = self.Lines.Line(It.span.start);

					self.Sites.push((
						Callee,

						super::super::Site::HelperSite { Args, Line },
					));
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::CallExpression,
	Traverse::{Visit, walk},
};

use super::HelperSite_Collector as Collector;
