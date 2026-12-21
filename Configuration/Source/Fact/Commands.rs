//! # Fact::Commands: the commands the source registers
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Command::Type>`: collects command
//!   ids only from `registerCommand('id', ...)` and
//!   `registerCommandAlias('alias', ...)` calls (bare or member), each with the
//!   line of the call. A file-local string constant used as the first argument
//!   resolves to its value; the constant declaration itself is not a row (the
//!   call site is the evidence).
//! - `MUST` resolve a file-local string constant used as a
//!   `registerCommand`/`registerCommandAlias` first argument (mechanism:
//!   `Consts` map).
//! - `MUST` record a `registerCommand` first argument verbatim (mechanism:
//!   `Push_With`).
//! - Refuses a non-string or unresolved id (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `ID`, `Line` and
//!   `Derivation` are filled.
//! - Constants are collected only from `const`/`let` string literal or `TSAs`
//!   string initializers in the same file.
//! - Object `id` properties, class `ID` fields and `new ApiCommand(...)` are
//!   not registration sites and emit no rows; the oracle counts only
//!   `registerCommand`/`registerCommandAlias` calls.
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
