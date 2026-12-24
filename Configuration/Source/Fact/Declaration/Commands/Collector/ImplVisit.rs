//! # Fact::Declaration::Commands::Collector::ImplVisit: collect command registrations
//!
//! ## Contract
//!
//! - `Visit::visit_variable_declarator`: records file-local string constants
//!   for later resolution.
//! - `Visit::visit_call_expression`: records `registerCommand` and
//!   `registerCommandAlias` ids.
//!
//! ## Limits
//!
//! - A constant declaration itself is not a command row.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		match &It.id {
			BindingPattern::BindingIdentifier(Ident) => {
				match &It.init {
					Some(Init) => {
						let Text = match Init {
							Expression::StringLiteral(One) => {
								One.value.as_str().map(|Each| Each.to_string())
							},

							Expression::TSAsExpression(One) => {
								match &One.expression {
									Expression::StringLiteral(Lit) => {
										Lit.value
											.as_str()
											.map(|Each| Each.to_string())
									},

									_ => None,
								}
							},

							_ => None,
						};

						match Text {
							Some(Text) => {
								// The const table resolves identifier arguments
								// at the call site; the const declaration
								// itself is not a registration.
								self.Consts.insert(
									Ident.name.to_string(),
									Text.clone(),
								);
							},

							None => {},
						}
					},

					None => {},
				}
			},

			_ => {},
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			let Derivation = match self.Is_Alias(&It.callee) {
				true => "oxc:registerCommandAlias",

				false => "oxc:registerCommand",
			};

			match It.arguments.first() {
				Some(First) => {
					let ID = match First {
						Argument::StringLiteral(One) => {
							One.value.as_str().map(|Each| Each.to_string())
						},

						Argument::Identifier(One) => {
							self.Consts.get(One.name.as_str()).cloned()
						},

						_ => None,
					};

					match ID {
						Some(ID) => {
							self.Push_With(&ID, It.span.start, Derivation);
						},

						None => {},
					}
				},

				None => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

use super::Struct as Collector;
