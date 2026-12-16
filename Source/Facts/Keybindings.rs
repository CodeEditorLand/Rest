//! # Facts::Keybindings: the keybinding rules the source registers
//!
//! ## What this is
//!
//! Every `KeybindingsRegistry.registerKeybindingRule({...})` or
//! `registerCommandAndKeybindingRule({...})` call in the pinned upstream
//! source: the command id, the key expression text, the when-clause text, the
//! platform text (empty when absent), the module and the line.
//!
//! ## Why it exists
//!
//! Keybindings are part of the command surface an Element must keep or
//! decide; deriving them from source lets `Every_Keybinding_Is_Modelled`
//! compare the `Keybinding` table against the source.
//!
//! ## What it refuses
//!
//! - A rule without an `id` property: not a declared keybinding.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use std::collections::HashMap;

use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	ObjectProperty,
	PropertyKey,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the registered keybinding rules from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Keybinding::Type> {
	let mut Collector =
		Collector { Text, Out:Vec::new(), Consts:HashMap::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Keybinding::Type>,

	Consts:HashMap<String, String>,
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

	fn Push(
		&mut self,
		Command:&str,
		Key:&str,
		When:&str,
		Platform:&str,
		Start:u32,
	) {
		if Command.is_empty() || Key.is_empty() {
			return;
		}

		let Line = self.Line(Start);

		self.Out.push(Store::Keybinding::Type {
			Command:Command.to_string(),

			Key:Key.to_string(),

			When:When.to_string(),

			Platform:Platform.to_string(),

			Module:String::new(),

			Line:Some(Line),
		});
	}

	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerKeybindingRule"
					|| One.property.name == "registerCommandAndKeybindingRule"
			},

			Expression::Identifier(One) => {
				One.name == "registerKeybindingRule"
					|| One.name == "registerCommandAndKeybindingRule"
			},

			_ => false,
		}
	}

	/// Read the rule object's properties into one row.
	fn Rule(
		&self,
		Object:&oxc_ast::ast::ObjectExpression<'a>,
		Start:u32,
	) -> Option<(String, String, String, String)> {
		let mut Command = String::new();

		let mut Key = String::new();

		let mut When = String::new();

		let mut Platform = String::new();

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
				"id" => {
					Command = match &One.value {
						Expression::StringLiteral(Lit) => {
							Lit.value
								.as_str()
								.map(|Each| Each.to_string())
								.unwrap_or_default()
						},

						Expression::Identifier(Ident) => {
							self.Consts
								.get(Ident.name.as_str())
								.cloned()
								.unwrap_or_default()
						},

						_ => String::new(),
					};
				},

				"primary" | "keybinding" | "secondary" => {
					if Key.is_empty() {
						Key = self.Slice(
							One.value.span().start,
							One.value.span().end,
						);
					}
				},

				"when" => {
					When = self
						.Slice(One.value.span().start, One.value.span().end);
				},

				"platform" => {
					Platform = self
						.Slice(One.value.span().start, One.value.span().end);
				},

				_ => {},
			}
		}

		let _ = Start;

		Some((Command, Key, When, Platform))
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if let Some(Init) = &It.init {
				if let Expression::StringLiteral(One) = Init {
					if let Some(Text) = One.value.as_str() {
						self.Consts
							.insert(Ident.name.to_string(), Text.to_string());
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			if let Some(First) = It.arguments.first() {
				if let Argument::ObjectExpression(Object) = First {
					if let Some((Command, Key, When, Platform)) =
						self.Rule(Object, It.span.start)
					{
						self.Push(
							&Command,
							&Key,
							&When,
							&Platform,
							It.span.start,
						);
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_object_property(&mut self, _It:&ObjectProperty<'a>) {
		// Rules are read from the call argument, not from nested properties.
	}
}
