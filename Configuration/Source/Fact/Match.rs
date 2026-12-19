//! # Fact::Match: one generic matcher over the declared fact kinds
//!
//! ## What this is
//!
//! Interprets `FactKind` patterns over an already-parsed OXC program: a node
//! kind (`CallExpression` or `VariableDeclarator`), the callee or member name,
//! the callee form (`Any`, `Member`, `Bare`), and the argument position that
//! carries the string literal key. One matcher serves every declared kind;
//! adding a kind is a row, not a visitor. A call hit also carries the second
//! argument's source text (`Target`) and the first service-shaped identifier in
//! it (`Service`), so the channel collector is a row too.
//!
//! ## Why it exists
//!
//! Key extraction and target text are the two text-reading halves of a match;
//! they live in `Extract` and `Target` so this module is only the selection
//! (`Find`) and the visitor that emits `Hit`s.
//!
//! ## What it refuses
//!
//! - A kind whose node or callee does not match: no hits, never a guess. A
//!   non-numeric argument position falls back to index 0 (`unwrap_or(0)`) in
//!   `Extract::Key_Of` / `Collector::visit_variable_declarator` rather than
//!   refusing the row.
//! - A callee form the declaration does not name: no hit.
//!
//! ## Schema index
//!
//! `Match` declares `Hit`/`From` and two children: `Extract`, `Target`.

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
	pub ID:String,

	pub Key:String,

	pub Line:u32,

	pub Target:String,

	pub Service:String,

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

fn Callee_Name(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.to_string())
		},

		_ => None,
	}
}

fn Form_Ok(Form:&str, Callee:&Expression<'_>) -> bool {
	match Form {
		"Member" => matches!(Callee, Expression::StaticMemberExpression(_)),

		"Bare" => matches!(Callee, Expression::Identifier(_)),

		_ => true,
	}
}

struct Collector<'a> {
	Text:&'a str,

	Kinds:&'a [Store::FactKind::Type],

	Out:Vec<Hit>,

	Consts:bbtree::unsync::BBTreeMap<String, String>,
}

impl<'a> Collector<'a> {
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

						let Value = Kind.Value.clone();

						let Id = Kind.Id.clone();

						let Index = Arg
							.split('.')
							.next()
							.and_then(|Each| Each.parse::<usize>().ok())
							.unwrap_or(0);

						match Extract::Key_Of(
							self.Text,
							It,
							&Arg,
							&Value,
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
									ID:Id,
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
								let Index =
									Kind.Arg.parse::<usize>().unwrap_or(0);

								let Id = Kind.Id.clone();

								match Extract::Arg_String(Call, Index) {
									Some(Key) => {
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
											ID:Id,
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
