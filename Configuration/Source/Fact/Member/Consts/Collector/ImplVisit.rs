//! # Fact::Member::Consts::Collector::ImplVisit: collect shaped string constants
//!
//! ## Contract
//!
//! - `Visit::visit_variable_declarator`: records a shaped constant whose
//!   initializer is a string literal or a `TSAs` string literal.
//!
//! ## Limits
//!
//! - Only all-caps or channel-shaped names are collected; no constant
//!   evaluation.

impl<'a> Visit<'a> for Collector {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Ident) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		let Name = Ident.name.as_str();

		if (!Name.is_empty()
			&& Name.chars().all(|Each| {
				Each.is_ascii_uppercase()
					|| Each.is_ascii_digit()
					|| Each == '_'
			}))
			|| Name.starts_with("ipc")
			|| Name.ends_with("Channel")
			|| Name.ends_with("ChannelName")
			|| Name.ends_with("Id")
		{
			if let Some(Value) = match &It.init {
				Some(Expression::StringLiteral(Lit)) => {
					Lit.value.as_str().map(str::to_string)
				},

				Some(Expression::TSAsExpression(As)) => {
					match &As.expression {
						Expression::StringLiteral(Lit) => {
							Lit.value.as_str().map(str::to_string)
						},

						_ => None,
					}
				},

				_ => None,
			} {
				self.Out.push((Name.to_string(), Value));
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{BindingPattern, Expression, VariableDeclarator};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::Struct as Collector;
