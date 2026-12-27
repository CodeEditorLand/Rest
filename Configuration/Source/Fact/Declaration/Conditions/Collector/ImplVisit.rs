//! # Fact::Declaration::Conditions::Collector::ImplVisit: collect condition sites
//!
//! ## Contract
//!
//! - `Visit::visit_identifier_reference`: records every host-question
//!   identifier reference.
//! - `Visit::visit_static_member_expression`: records `process.platform`.
//!
//! ## Limits
//!
//! - Only the listed identifiers and the static `process.platform` member read
//!   are recognised.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
		if Kinds::Const.contains(&It.name.as_str()) {
			let Name = It.name.to_string();

			self.Push(&Name, It.span.start);
		}
	}

	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		match &It.object {
			Expression::Identifier(Object) => {
				if Object.name == "process" && It.property.name == "platform" {
					self.Push("process.platform", It.span.start);
				}
			},

			_ => {},
		}

		walk::walk_static_member_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, IdentifierReference, StaticMemberExpression};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::{super::Kinds, Struct as Collector};
