//! # Fact::Analysis::Match::Collector::ImplVisit: match declared kinds and emit hits
//!
//! ## Contract
//!
//! - `Visit::visit_function`: tracks the enclosing top-level function and its
//!   parameter names so a helper parameter can resolve through call sites.
//! - `Visit::visit_call_expression`: matches declared call kinds and emits hits
//!   (including helper-parameter resolution).
//! - `Visit::visit_variable_declarator`: records file-local constants and
//!   matches declared declarator kinds.
//!
//! ## Limits
//!
//! - Only `CallExpression` and `VariableDeclarator` nodes are matched.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_function(&mut self, It: &Function<'a>, Flags: ScopeFlags) {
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

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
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

								self.Out.push(Hit::MatchHit {
									Call_Line: self.Lines.Line(It.span.start),
									ID,
									Interface,
									Key,
									Line: self.Lines.Line(Start),
									Props,
									Service,
									Symbol: String::new(),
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

												self.Out.push(Hit::MatchHit {
													Call_Line: Site.Line,
													ID: ID.clone(),
													Interface: Interface
														.clone(),
													Key: Key.clone(),
													Line: Site.Line,
													Props: Props.clone(),
													Service: Service.clone(),
													Symbol: String::new(),
													Target: Target.clone(),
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

		It: &Syntactic::TypeScript::Oxc::Ast::ast::VariableDeclarator<'a>,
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

							match match &Prop_One.value {
								Expression::StringLiteral(Lit) => {
									Lit.value.as_str()
								},

								_ => None,
							} {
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

										self.Out.push(Hit::MatchHit {
											Call_Line: self
												.Lines
												.Line(It.span.start),
											ID,
											Interface: Target::Interface::Fn(
												self.Text, Call,
											),
											Key,
											Line: self
												.Lines
												.Line(It.span.start),
											Props: Vec::new(),
											Service: String::new(),
											Symbol,
											Target: String::new(),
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

use Syntactic::TypeScript::{
	Oxc::{
		Ast::ast::{
			BindingPattern,
			CallExpression,
			Expression,
			Function,
			ObjectPropertyKind,
			PropertyKey,
		},
		Syntax::scope::ScopeFlags,
	},
	Traverse::{Visit, walk},
};

use super::{
	super::{Callee, Extract, Hit, Target},
	MatchCollectorRow as Collector,
};
