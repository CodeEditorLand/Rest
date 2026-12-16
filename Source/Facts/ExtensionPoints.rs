//! # Facts::ExtensionPoints: the extension points the source declares
//!
//! ## What this is
//!
//! Every `ExtensionsRegistry.registerExtensionPoint({ extensionPoint: '...',
//! ... })` call in the pinned upstream source: the extension point name (`Id`),
//! the owning module (`Owner`), the module and the line.
//!
//! ## Why it exists
//!
//! Extension points are the contribution surface VSCode exposes to
//! extensions; deriving them from source lets
//! `Every_Extension_Point_Is_Modelled` compare the `ExtensionPoint` table
//! against the source.
//!
//! ## What it refuses
//!
//! - A call without an `extensionPoint` string property: not a declaration.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use oxc_ast::ast::{Argument, CallExpression, Expression, PropertyKey};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the declared extension points from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::ExtensionPoint::Type> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::ExtensionPoint::Type>,
}

impl<'a> Collector<'a> {
	fn Line(&self, At:u32) -> u32 {
		let At = (At as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerExtensionPoint"
			},

			Expression::Identifier(One) => One.name == "registerExtensionPoint",

			_ => false,
		}
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			if let Some(Argument::ObjectExpression(Object)) =
				It.arguments.first()
			{
				for Prop in &Object.properties {
					let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(One) =
						Prop
					else {
						continue;
					};

					let Name = match &One.key {
						PropertyKey::StaticIdentifier(Ident) => {
							Ident.name.as_str()
						},

						_ => continue,
					};

					if Name != "extensionPoint" {
						continue;
					}

					if let Expression::StringLiteral(Lit) = &One.value {
						if let Some(Id) = Lit.value.as_str() {
							self.Out.push(Store::ExtensionPoint::Type {
								Id:Id.to_string(),

								Owner:String::new(),

								Module:String::new(),

								Line:Some(self.Line(One.span.start)),
							});
						}
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
