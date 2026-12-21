//! # Fact::Match: one generic matcher over the declared fact kinds
//!
//! ## Contract
//!
//! - `Hit`: one matched fact: `ID` (fact kind), `Key`, `Line`, `Target`,
//!   `Service`, `Interface`, `Props`, `Call_Line` and `Symbol`.
//! - `From(<Text>, &Program, &[Store::FactKind::Type]) -> Vec<Hit>`: runs every
//!   declared kind over one parsed program with an empty enum table.
//! - `From_With(<Text>, &Program, &[Store::FactKind::Type], &BBTreeMap) ->
//!   Vec<Hit>`: the same with an external key table (`Enum.Member -> value`)
//!   preloaded into the constant map.
//! - `MUST` match only rows whose `Claimed` is true, whose `Node` matches,
//!   whose `Callee` list contains the callee name, and whose `Form` matches the
//!   callee form (mechanism: `Find`/`Form_Ok`).
//! - Refuses a kind whose node or callee does not match with no hit (mechanism:
//!   `Option`/`match`); a non-numeric argument position falls back to index 0
//!   rather than refusing the row.
//!
//! ## Limits
//!
//! - Only `CallExpression` and `VariableDeclarator` nodes are matched.
//! - A hit with an empty key is dropped; object-literal properties are read
//!   from the argument at the numeric index.
//!
//! Because: key extraction and target text live in `Extract` and `Target`, so
//! this module is only the selection and the visitor that emits hits.

pub mod Extract;

pub mod Target;

use oxc_ast::ast::{
	BindingPattern,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
use oxc_ast_visit::{Visit, walk};

/// One matched fact: the kind, the literal key, the line, and for calls the
/// second argument text and the first service-shaped identifier in it.
pub struct Hit {
	/// The fact kind id that matched (`Commands`, `Channels`, ...).
	pub ID:String,

	/// The literal or resolved key at the declared argument position.
	pub Key:String,

	/// The 1-based line of the key.
	pub Line:u32,

	/// The second argument's source text, normalised and capped at 160 chars.
	pub Target:String,

	/// The first service-shaped identifier in `Target`, or empty.
	pub Service:String,

	/// The call's generic type arguments without angle brackets, or empty.
	pub Interface:String,

	/// The object-argument properties `(name, text)` when the argument is an
	/// object literal (string literal value, else the expression's source
	/// text).
	pub Props:Vec<(String, String)>,

	/// The line of the call itself (the key may be an object property on
	/// another line).
	pub Call_Line:u32,

	/// The binding identifier of a `VariableDeclarator` hit (empty for calls).
	pub Symbol:String,
}

/// Run every declared kind over one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> Vec<Hit> {
	From_With(Text, Program, Kinds, &bbtree::unsync::BBTreeMap::new())
}

/// The matcher with an external key table (`Enum.Member -> value`) preloaded
/// into the constant map: a cross-file enum member resolves like a file-local
/// constant.
pub fn From_With<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Hit> {
	let mut Consts = bbtree::unsync::BBTreeMap::new();

	for (Key, Value) in Enums.iter() {
		Consts.insert(Key.clone(), Value.clone());
	}

	let mut Collector = Collector { Consts, Kinds, Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// The callee name for an identifier or static member call.
fn Callee_Name(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.to_string())
		},

		_ => None,
	}
}

/// Whether the callee matches the declared form (`Member`, `Bare` or any).
fn Form_Ok(Form:&str, Callee:&Expression<'_>) -> bool {
	match Form {
		"Member" => matches!(Callee, Expression::StaticMemberExpression(_)),

		"Bare" => matches!(Callee, Expression::Identifier(_)),

		_ => true,
	}
}

/// Collects fact hits from one program.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The fact kind rows to interpret.
	Kinds:&'a [Store::FactKind::Type],

	/// The hits collected so far.
	Out:Vec<Hit>,

	/// The file-local and enum constant table.
	Consts:bbtree::unsync::BBTreeMap<String, String>,
}

impl<'a> Collector<'a> {
	/// The first claimed kind matching the node kind, callee name and form.
	fn Find(
		&self,

		Node:&str,

		Callee:&str,

		Form:&Expression<'_>,
	) -> Option<&Store::FactKind::Type> {
		self.Kinds.iter().find(|Each| {
			Each.Claimed
				&& Each.Node == Node
				&& Each.Callee.split(',').any(|Name| Name.trim() == Callee)
				&& Form_Ok(&Each.Form, Form)
		})
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee_Name(&It.callee) {
			Some(Callee) => {
				match self.Find("CallExpression", &Callee, &It.callee) {
					Some(Kind) => {
						let Arg = Kind.Arg.clone();

						let ID = Kind.ID.clone();

						let Index = Arg
							.split('.')
							.next()
							.and_then(|Each| Each.parse::<usize>().ok())
							.unwrap_or(0);

						match Extract::Key_Of(
							self.Text,
							It,
							&Arg,
							&Kind.Value.clone(),
							&self.Consts,
						) {
							Some((Key, Start)) => {
								if Key.is_empty() {
									walk::walk_call_expression(self, It);

									return;
								}

								let Target = Target::Target_Of(self.Text, It);

								let Service = Target::First_Service(&Target);

								let Interface =
									Target::Interface_Of(self.Text, It);

								let Props =
									Extract::Props_Of(self.Text, It, Index);

								self.Out.push(Hit {
									Call_Line:Extract::Line_Of(
										self.Text,
										It.span.start,
									),
									ID,
									Interface,
									Key,
									Line:Extract::Line_Of(self.Text, Start),
									Props,
									Service,
									Symbol:String::new(),
									Target,
								});
							},

							None => {},
						}
					},

					None => {},
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_variable_declarator(
		&mut self,

		It:&oxc_ast::ast::VariableDeclarator<'a>,
	) {
		match &It.id {
			BindingPattern::BindingIdentifier(Ident) => {
				match &It.init {
					Some(Expression::StringLiteral(Lit)) => {
						match Lit.value.as_str() {
							Some(Value) => {
								self.Consts.insert(
									Ident.name.to_string(),
									Value.to_string(),
								);
							},

							None => {},
						}
					},

					Some(Expression::ObjectExpression(Object)) => {
						for One in &Object.properties {
							let ObjectPropertyKind::ObjectProperty(Prop_One) =
								One
							else {
								continue;
							};

							let Name = match &Prop_One.key {
								PropertyKey::StaticIdentifier(Key) => {
									Key.name.as_str()
								},

								_ => continue,
							};

							let Value = match &Prop_One.value {
								Expression::StringLiteral(Lit) => {
									Lit.value.as_str()
								},

								_ => None,
							};

							match Value {
								Some(Value) => {
									self.Consts.insert(
										format!("{}.{}", Ident.name, Name),
										Value.to_string(),
									);
								},

								None => {},
							}
						}
					},

					_ => {},
				}
			},

			_ => {},
		}

		match &It.init {
			Some(Expression::CallExpression(Call)) => {
				match Callee_Name(&Call.callee) {
					Some(Callee) => {
						match self.Find(
							"VariableDeclarator",
							&Callee,
							&Call.callee,
						) {
							Some(Kind) => {
								let ID = Kind.ID.clone();

								match Extract::Key_Of(
									self.Text,
									Call,
									&Kind.Arg.clone(),
									&Kind.Value.clone(),
									&self.Consts,
								) {
									Some((Key, _Start)) => {
										if Key.is_empty() {
											walk::walk_variable_declarator(
												self, It,
											);

											return;
										}

										let Symbol = match &It.id {
											BindingPattern::BindingIdentifier(One) => {
												One.name.to_string()
											},

											_ => String::new(),
										};

										self.Out.push(Hit {
											Call_Line:Extract::Line_Of(
												self.Text,
												It.span.start,
											),
											ID,
											Interface:Target::Interface_Of(
												self.Text, Call,
											),
											Key,
											Line:Extract::Line_Of(
												self.Text,
												It.span.start,
											),
											Props:Vec::new(),
											Service:String::new(),
											Symbol,
											Target:String::new(),
										});
									},

									None => {},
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
}
