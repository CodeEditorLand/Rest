//! # NLS::Replace::Rewrite::Collector::ImplVisit: record replaced calls
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records one hit when the call has a
//!   replacement.
//!
//! ## Limits
//!
//! - A call with no replacement is left alone.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		if let Some(Replacement) = self.Replacement(It) {
			self.Hits.push(Hit {
				Start: It.span.start as usize,

				End: It.span.end as usize,

				Replacement,
			});
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::CallExpression,
	Traverse::{Visit, walk},
};

use super::{
	super::super::Contract::Hit::ContractHitRow as Hit,
	RewriteCollectorRow as Collector,
};
