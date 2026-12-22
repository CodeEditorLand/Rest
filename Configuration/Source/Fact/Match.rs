//! # Fact::Match: one generic matcher over the declared fact kinds
//!
//! ## Contract
//!
//! - `Hit`: one matched fact: `ID` (fact kind), `Key`, `Line`, `Target`,
//!   `Service`, `Interface`, `Props`, `Call_Line` and `Symbol`.
//! - `From(<Text>, &Program, &[Store::FactKind::Type]) -> Vec<Hit::Struct>`:
//!   runs every declared kind over one parsed program with an empty enum table.
//! - `From_With(<Text>, &Program, &[Store::FactKind::Type], &BBTreeMap) ->
//!   Vec<Hit::Struct>`: the same with an external key table (`Enum.Member ->
//!   value`) preloaded into the constant map.
//! - `MUST` match only rows whose `Claimed` is true, whose `Node` matches,
//!   whose `Callee` list contains the callee name, and whose `Form` matches the
//!   callee form (mechanism: `Find`/`Form::Fn`).
//! - Refuses a kind whose node or callee does not match with no hit (mechanism:
//!   `Option`/`match`); a non-numeric argument position falls back to index 0
//!   rather than refusing the row.
//! - `MUST` resolve a key that is a parameter of a same-file top-level helper
//!   function through that function's same-file call sites: when `Key` yields
//!   `None` and `Extract::Key::Identifier::Fn` names a parameter of the
//!   enclosing top-level function, one hit is emitted per call site with `Key`
//!   resolved from the call's argument at the parameter's index and
//!   `Line`/`Call_Line` set to the call site line (mechanism: `Helpers_Of`
//!   pre-pass, `Site` table and `Collector::visit_function`).
//!
//! ## Limits
//!
//! - Only `CallExpression` and `VariableDeclarator` nodes are matched.
//! - A hit with an empty key is dropped; object-literal properties are read
//!   from the argument at the numeric index.
//! - Helper-parameter resolution covers same-file top-level
//!   `FunctionDeclaration`s only: no cross-file helper calls, no nested
//!   functions, no forwarding of a parameter through another call or object
//!   field, and one level only. Helper call arguments resolve from string
//!   literals and the supplied enum table (`Enums`), not from file-local
//!   variables.
//!
//! Cohesive mechanism: `From`, `From_With`, `Site`, `Helpers`,
//! `Site_Collector`, `Helpers_Of` and `Collector` are one matcher: the visitor
//! owns the helper pre-pass and the constant table it resolves keys through.
//!
//! Because: key extraction and target text live in `Extract` and `Target`, so
//! this module is only the selection and the visitor that emits hits.

pub mod Callee;

pub mod Extract;

pub mod Form;

pub mod Hit;

pub mod Target;

use oxc_ast::ast::{
	BindingPattern,
	CallExpression,
	Expression,
	Function,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_syntax::scope::ScopeFlags;

/// Run every declared kind over one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> Vec<Hit::Struct> {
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
) -> Vec<Hit::Struct> {
	let mut Consts = bbtree::unsync::BBTreeMap::new();

	for (Key, Value) in Enums.iter() {
		Consts.insert(Key.clone(), Value.clone());
	}

	let Lines = Extract::Index::Struct::New(Text);

	let Helpers = Helpers_Of(Text, Program, &Consts, &Lines);

	let mut Collector = Collector {
		Consts,

		Current:None,

		Depth:0,

		Helpers,

		Kinds,

		Lines,

		Out:Vec::new(),

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// One same-file call site of a helper function: its line and each argument
/// resolved to a string key.
struct Site {
	Line:u32,

	Args:Vec<Option<String>>,
}

/// Same-file top-level helper functions: each parameter name list and the
/// call sites that pass a key into it.
struct Helpers {
	Params:bbtree::unsync::BBTreeMap<String, Vec<String>>,

	Sites:Vec<(String, Site)>,
}

/// The call-site visitor for the helper pre-pass.
struct Site_Collector<'a> {
	Text:&'a str,

	Lines:&'a Extract::Index::Struct,

	Params:&'a bbtree::unsync::BBTreeMap<String, Vec<String>>,

	Consts:&'a bbtree::unsync::BBTreeMap<String, String>,

	Sites:&'a mut Vec<(String, Site)>,
}

impl<'a> Visit<'a> for Site_Collector<'_> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee::Fn(&It.callee) {
			Some(Callee) => {
				if self.Params.contains_key(&Callee) {
					let Args:Vec<Option<String>> = (0..It.arguments.len())
						.map(|Index| {
							Extract::Argument::Value::Fn(
								self.Text,
								It,
								Index,
								self.Consts,
							)
						})
						.collect();

					let Line = self.Lines.Line(It.span.start);

					self.Sites.push((Callee, Site { Args, Line }));
				}
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}

/// Collect the same-file top-level `FunctionDeclaration` parameter names and
/// the same-file call sites per helper callee, each argument resolved through
/// `Extract::Argument::Value::Fn`.
fn Helpers_Of<'a>(
	Text:&'a str,

	Program:&Program<'a>,

	Consts:&bbtree::unsync::BBTreeMap<String, String>,

	Lines:&'a Extract::Index::Struct,
) -> Helpers {
	let mut Params:bbtree::unsync::BBTreeMap<String, Vec<String>> =
		bbtree::unsync::BBTreeMap::new();

	for One in &Program.body {
		let Statement::FunctionDeclaration(Fn_Decl) = One else {
			continue;
		};

		let Some(ID) = &Fn_Decl.id else {
			continue;
		};

		Params.insert(ID.name.to_string(), {
			let Eliminated:Vec<String> = Fn_Decl
				.params
				.items
				.iter()
				.filter_map(|Param| {
					match &Param.pattern {
						BindingPattern::BindingIdentifier(Ident) => {
							Some(Ident.name.to_string())
						},

						_ => None,
					}
				})
				.collect();

			Eliminated
		});
	}

	let mut Sites:Vec<(String, Site)> = Vec::new();

	let mut Collector = Site_Collector {
		Consts,

		Lines,

		Params:&Params,

		Sites:&mut Sites,

		Text,
	};

	Collector.visit_program(Program);

	Helpers { Params, Sites }
}

/// Collects fact hits from one program.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The line index of `Text`.
	Lines:Extract::Index::Struct,

	/// The fact kind rows to interpret.
	Kinds:&'a [Store::FactKind::Type],

	/// The hits collected so far.
	Out:Vec<Hit::Struct>,

	/// The file-local and enum constant table.
	Consts:bbtree::unsync::BBTreeMap<String, String>,

	/// The same-file helper functions and their call sites.
	Helpers:Helpers,

	/// The enclosing top-level function name and parameter names, if any.
	Current:Option<(String, Vec<String>)>,

	/// The function nesting depth, so only top-level functions qualify.
	Depth:usize,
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
				&& Form::Fn(&Each.Form, Form)
		})
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_function(&mut self, It:&Function<'a>, Flags:ScopeFlags) {
		let Previous = self.Current.take();

		let Was_Top = self.Depth == 0;

		self.Depth += 1;

		if Was_Top {
			if let Some(ID) = &It.id {
				if let Some(Params) = self.Helpers.Params.get(ID.name.as_str())
				{
					self.Current = Some((ID.name.to_string(), Params.clone()));
				}
			}
		}

		walk::walk_function(self, It, Flags);

		self.Depth -= 1;

		self.Current = Previous;
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		match Callee::Fn(&It.callee) {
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

						match Extract::Key::Fn(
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

								let Target = Target::Fn(self.Text, It);

								let Service = Target::Service::Fn(&Target);

								let Interface =
									Target::Interface::Fn(self.Text, It);

								let Props = Extract::Properties::Fn(
									self.Text, It, Index,
								);

								self.Out.push(Hit::Struct {
									Call_Line:self.Lines.Line(It.span.start),
									ID,
									Interface,
									Key,
									Line:self.Lines.Line(Start),
									Props,
									Service,
									Symbol:String::new(),
									Target,
								});
							},

							None => {
								let Current = self.Current.clone();

								if let Some((Enclosing, Params)) = Current {
									if let Some(Param) =
										Extract::Key::Identifier::Fn(It, &Arg)
									{
										if let Some(Position) = Params
											.iter()
											.position(|Each| *Each == Param)
										{
											let Target =
												Target::Fn(self.Text, It);

											let Service =
												Target::Service::Fn(&Target);

											let Interface =
												Target::Interface::Fn(
													self.Text, It,
												);

											let Props = Extract::Properties::Fn(
												self.Text, It, Index,
											);

											for (Callee, Site) in
												&self.Helpers.Sites
											{
												if *Callee != Enclosing {
													continue;
												}

												let Some(Some(Key)) =
													Site.Args.get(Position)
												else {
													continue;
												};

												if Key.is_empty() {
													continue;
												}

												self.Out.push(Hit::Struct {
													Call_Line:Site.Line,
													ID:ID.clone(),
													Interface:Interface.clone(),
													Key:Key.clone(),
													Line:Site.Line,
													Props:Props.clone(),
													Service:Service.clone(),
													Symbol:String::new(),
													Target:Target.clone(),
												});
											}
										}
									}
								}
							},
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
				match Callee::Fn(&Call.callee) {
					Some(Callee) => {
						match self.Find(
							"VariableDeclarator",
							&Callee,
							&Call.callee,
						) {
							Some(Kind) => {
								let ID = Kind.ID.clone();

								match Extract::Key::Fn(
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

										self.Out.push(Hit::Struct {
											Call_Line:self
												.Lines
												.Line(It.span.start),
											ID,
											Interface:Target::Interface::Fn(
												self.Text, Call,
											),
											Key,
											Line:self.Lines.Line(It.span.start),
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
