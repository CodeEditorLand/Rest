//! # Fact::Commands: the commands the source registers
//!
//! ## What this is
//!
//! Every `registerCommand('id', ...)` call in the pinned upstream source: the
//! command id, module, line, file digest and side.
//!
//! ## Why it exists
//!
//! Commands are part of the capability surface an Element must keep, route or
//! decide. Deriving them from source replaces hand-written lists (e.g.
//! Mountain's command bootstrap) and lets a coverage check compare the command
//! table against the source.
//!
//! ## What it refuses
//!
//! - A command without a string-literal id: not a declared command.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use bbtree::unsync::BBTreeMap;

use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	NewExpression,
	ObjectProperty,
	PropertyDefinition,
	PropertyKey,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the registered commands from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Command::Type> {
	let mut Collector =
		Collector { Text, Out:Vec::new(), Consts:BBTreeMap::new() };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects `registerCommand('id')` calls (bare or via a registry member).
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Command::Type>,

	Consts:BBTreeMap<String, String>,
}

impl<'a> Collector<'a> {
	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommand",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
			},

			_ => false,
		}
	}

	fn Looks(&self, Id:&str) -> bool { Id.contains('.') && !Id.contains(' ') }

	fn Push(&mut self, Id:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Out.push(Store::Command::Type {
			Id:Id.to_string(),

			Module:String::new(),

			Line:Some(Line),

			SourceSha256:None,

			Side:String::new(),

			Derivation:String::from("oxc:registerCommand"),
		});
	}
}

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
								self.Consts.insert(
									Ident.name.to_string(),
									Text.clone(),
								);

								let Name = Ident.name.as_str();

								if (Name.contains("COMMAND_ID")
									|| Name.ends_with("_ID"))
									&& self.Looks(&Text)
								{
									self.Push(&Text, It.span.start);
								}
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

	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("id") {
			let Text = match &It.value {
				Expression::StringLiteral(One) => {
					One.value.as_str().map(|Each| Each.to_string())
				},

				Expression::Identifier(One) => {
					self.Consts.get(One.name.as_str()).cloned()
				},

				_ => None,
			};

			match Text {
				Some(Text) => {
					if self.Looks(&Text) {
						self.Push(&Text, It.span.start);
					}
				},

				None => {},
			}
		}

		walk::walk_object_property(self, It);
	}

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("ID") {
			match &It.value {
				Some(Value) => {
					let Text = match Value {
						Expression::StringLiteral(One) => {
							One.value.as_str().map(|Each| Each.to_string())
						},

						_ => None,
					};

					match Text {
						Some(Text) => {
							if self.Looks(&Text) {
								self.Push(&Text, It.span.start);
							}
						},

						None => {},
					}
				},

				None => {},
			}
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
		match &It.callee {
			Expression::Identifier(Callee) => {
				if Callee.name == "ApiCommand" {
					for Each in It.arguments.iter().take(2) {
						match Each {
							Argument::StringLiteral(One) => {
								match One.value.as_str() {
									Some(Text) => {
										if self.Looks(Text)
											|| Text.starts_with('_')
											|| Text == "setContext"
										{
											self.Push(Text, It.span.start);
										}
									},

									None => {},
								}
							},

							_ => {},
						}
					}
				}
			},

			_ => {},
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			match It.arguments.first() {
				Some(First) => {
					let Id = match First {
						Argument::StringLiteral(One) => {
							One.value.as_str().map(|Each| Each.to_string())
						},

						Argument::Identifier(One) => {
							self.Consts.get(One.name.as_str()).cloned()
						},

						_ => None,
					};

					match Id {
						Some(Id) => {
							self.Push(&Id, It.span.start);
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
