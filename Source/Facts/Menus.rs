//! # Facts::Menus: the menu items the source appends
//!
//! ## What this is
//!
//! Every `MenuRegistry.appendMenuItem(MenuId.X, { command, group, when, ... })`
//! call in the pinned upstream source: the command id (a string literal or the
//! source text of the expression), the group text, the when-clause text, the
//! module and the line.
//!
//! ## Why it exists
//!
//! Menu contributions are part of the command surface an Element must keep or
//! decide; deriving them from source lets `Every_Menu_Is_Modelled` compare the
//! `Menu` table against the source.
//!
//! ## What it refuses
//!
//! - A call without a second object argument or without a `command`: not a menu
//!   item.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use oxc_ast::ast::{Argument, CallExpression, Expression, PropertyKey};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the appended menu items from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Menu::Type> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Menu::Type>,
}

impl<'a> Collector<'a> {
	fn Slice(&self, Start:u32, End:u32) -> String {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		self.Text[From..To].trim().to_string()
	}

	fn Line(&self, At:u32) -> u32 {
		let At = (At as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	fn Is_Append(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::StaticMemberExpression(One) => {
				One.property.name == "appendMenuItem"
					|| One.property.name == "appendMenuItems"
			},

			Expression::Identifier(One) => {
				One.name == "appendMenuItem" || One.name == "appendMenuItems"
			},

			_ => false,
		}
	}

	fn Item(
		&self,
		Object:&oxc_ast::ast::ObjectExpression<'a>,
	) -> Option<(String, String, String)> {
		let mut Command = String::new();

		let mut Group = String::new();

		let mut When = String::new();

		for Prop in &Object.properties {
			let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(One) = Prop
			else {
				continue;
			};

			let Name = match &One.key {
				PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

				_ => continue,
			};

			match Name {
				"command" => {
					match &One.value {
						Expression::StringLiteral(Lit) => {
							Command = Lit
								.value
								.as_str()
								.map(|Each| Each.to_string())
								.unwrap_or_default();
						},

						Other => {
							Command = self
								.Slice(Other.span().start, Other.span().end);
						},
					}
				},

				"group" => {
					match &One.value {
						Expression::StringLiteral(Lit) => {
							Group = Lit
								.value
								.as_str()
								.map(|Each| Each.to_string())
								.unwrap_or_default();
						},

						Other => {
							Group = self
								.Slice(Other.span().start, Other.span().end);
						},
					}
				},

				"when" => {
					When = self
						.Slice(One.value.span().start, One.value.span().end);
				},

				_ => {},
			}
		}

		if Command.is_empty() {
			return None;
		}

		Some((Command, Group, When))
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Append(&It.callee) {
			// The second argument is the item object.
			if let Some(Argument::ObjectExpression(Object)) =
				It.arguments.get(1)
			{
				if let Some((Command, Group, When)) = self.Item(Object) {
					self.Out.push(Store::Menu::Type {
						Command,

						Group,

						When,

						Module:String::new(),

						Line:Some(self.Line(It.span.start)),
					});
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
