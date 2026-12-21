//! # Fact::Commands: the commands the source registers
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Command::Type>`: collects command
//!   ids from `registerCommand('id', ...)` and `registerCommandAlias('alias',
//!   ...)` calls (bare or member), object `id` properties, class `ID` fields
//!   and `new ApiCommand(...)` first two string arguments, each with the line
//!   of the call/property/field. A file-local string constant used as an
//!   argument resolves to its value but the constant declaration itself is
//!   not a row (the call site is the evidence; the store key `ID@Module`
//!   would collapse the two).
//! - `MUST` resolve a file-local string constant used as a call argument, an
//!   object `id` value or a `registerCommand`/`registerCommandAlias` first
//!   argument (mechanism: `Consts` map).
//! - `MUST` record a `registerCommand` first argument verbatim, and filter
//!   constant, `id`-property, `ID`-field and `ApiCommand` ids through `Looks`
//!   (contains `.` and no space), except `ApiCommand` ids starting with `_` or
//!   equal to `setContext` (mechanism: `Looks`).
//! - Refuses a non-string or unresolved id (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `ID`, `Line` and
//!   `Derivation` are filled.
//! - Constants are collected only from `const`/`let` string literal or `TSAs`
//!   string initializers in the same file.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: commands are part of the capability surface an Element must keep,
//! route or decide, so deriving them from source replaces hand-written lists.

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
		Collector { Consts:BBTreeMap::new(), Out:Vec::new(), Text };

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
	/// Whether a callee is `registerCommand` or `registerCommandAlias` (bare or
	/// via a registry member).
	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => {
				One.name == "registerCommand"
					|| One.name == "registerCommandAlias"
			},

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
					|| One.property.name == "registerCommandAlias"
			},

			_ => false,
		}
	}

	/// Whether a callee is `registerCommandAlias`.
	fn Is_Alias(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommandAlias",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommandAlias"
			},

			_ => false,
		}
	}

	/// Whether an id looks like a dotted command id with no spaces.
	fn Looks(&self, ID:&str) -> bool { ID.contains('.') && !ID.contains(' ') }

	/// Record one command row at the 1-based line of `Start`.
	fn Push(&mut self, ID:&str, Start:u32) {
		self.Push_With(ID, Start, "oxc:registerCommand");
	}

	/// Record one command row with an explicit derivation at the 1-based line
	/// of `Start`.
	fn Push_With(&mut self, ID:&str, Start:u32, Derivation:&str) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Out.push(Store::Command::Type {
			Derivation:String::from(Derivation),

			ID:ID.to_string(),

			Line:Some(Line),

			Module:String::new(),

			Side:String::new(),

			SourceSha256:None,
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
								// The const table resolves identifier arguments at
								// the call site; the const declaration itself is
								// not a registration (the call site is the
								// evidence, and the store key collapses both to
								// the same `ID@Module` row).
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
