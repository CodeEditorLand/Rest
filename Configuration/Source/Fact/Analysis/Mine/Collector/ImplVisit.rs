//! # Fact::Analysis::Mine::Collector::ImplVisit: collect unclaimed call motifs
//!
//! ## Contract
//!
//! - `Visit::visit_call_expression`: records a motif for a call whose callee is
//!   an identifier or member property, whose name is not noise and whose first
//!   argument is a string literal or object expression.
//!
//! ## Limits
//!
//! - Only a callee name and line are recorded.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let Motif = match &It.callee {
			Expression::Identifier(One) => Some(One.name.to_string()),

			Expression::StaticMemberExpression(One) => {
				Some(One.property.name.to_string())
			},

			_ => None,
		};

		let Declares = matches!(
			It.arguments.first(),
			Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::StringLiteral(_))
				| Some(Syntactic::TypeScript::Oxc::Ast::ast::Argument::ObjectExpression(_))
		);

		match Motif.filter(|Name| !Is_Noise::Fn(Name) && Declares) {
			Some(Motif) => {
				let Line = self.Lines.Line(It.span.start);

				self.Out.push(Hit::Struct { Line, Motif });
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{CallExpression, Expression};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use super::{
	super::{Hit, Is_Noise},
	Struct as Collector,
};
