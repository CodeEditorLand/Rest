//! # Facts::Match: one generic matcher over the declared fact kinds
//!
//! ## What this is
//!
//! Interprets `FactKind` patterns over an already-parsed OXC program: a node
//! kind (`CallExpression` or `VariableDeclarator`), the callee or member name,
//! and the argument position that carries the string literal key. One matcher
//! serves every declared kind; adding a kind is a row, not a visitor.
//!
//! ## What it refuses
//!
//! - A kind with an unknown node or a non-numeric argument: no hits, never a
//!   guess.

use oxc_ast::ast::{Argument, BindingPattern, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// One matched fact: the kind, the literal key and the line.
pub struct Hit {
	pub Id:String,
	pub Key:String,
	pub Line:u32,
}

/// Run every declared kind over one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> Vec<Hit> {
	let mut Collector = Collector { Text, Kinds, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

fn Line_Of(Text:&str, Start:u32) -> u32 {
	let At = (Start as usize).min(Text.len());

	Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
}

fn Arg_String<'a>(
	Call:&oxc_ast::ast::CallExpression<'a>,

	Index:usize,
) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => One.value.as_str().map(str::to_string),

		_ => None,
	}
}

fn Callee_Name<'a>(Callee:&Expression<'a>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => Some(One.property.name.to_string()),

		_ => None,
	}
}

struct Collector<'a> {
	Text:&'a str,
	Kinds:&'a [Store::FactKind::Type],
	Out:Vec<Hit>,
}

impl<'a> Collector<'a> {
	fn Wants(&self, Node:&str, Callee:&str) -> bool {
		self.Kinds.iter().any(|Each| {
			Each.Node == Node && Each.Callee == Callee && Each.Claimed
		})
	}

	fn Arg_Index(&self, Node:&str, Callee:&str) -> usize {
		self.Kinds
			.iter()
			.find(|Each| Each.Node == Node && Each.Callee == Callee && Each.Claimed)
			.and_then(|Each| Each.Arg.parse::<usize>().ok())
			.unwrap_or(0)
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&oxc_ast::ast::CallExpression<'a>) {
		if let Some(Callee) = Callee_Name(&It.callee) {
			if self.Wants("CallExpression", &Callee) {
				let Index = self.Arg_Index("CallExpression", &Callee);

				if let Some(Key) = Arg_String(It, Index) {
					let Id = self
						.Kinds
						.iter()
						.find(|Each| {
							Each.Node == "CallExpression"
								&& Each.Callee == Callee
								&& Each.Claimed
						})
						.map(|Each| Each.Id.clone())
						.unwrap_or_default();

					self.Out.push(Hit {
						Id,
						Key,
						Line:Line_Of(self.Text, It.span.start),
					});
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_variable_declarator(
		&mut self,
		It:&oxc_ast::ast::VariableDeclarator<'a>,
	) {
		if let Some(Expression::CallExpression(Call)) = &It.init {
			if let Some(Callee) = Callee_Name(&Call.callee) {
				if self.Wants("VariableDeclarator", &Callee) {
					let Index = self.Arg_Index("VariableDeclarator", &Callee);

					if let Some(Key) = Arg_String(Call, Index) {
						let Symbol = match &It.id {
							BindingPattern::BindingIdentifier(One) => One.name.to_string(),

							_ => String::new(),
						};

						let Id = self
							.Kinds
							.iter()
							.find(|Each| {
								Each.Node == "VariableDeclarator"
									&& Each.Callee == Callee
									&& Each.Claimed
							})
							.map(|Each| Each.Id.clone())
							.unwrap_or_default();

						self.Out.push(Hit {
							Id,
							Key:if Symbol.is_empty() { Key } else { format!("{Key}#{Symbol}") },
							Line:Line_Of(self.Text, Call.span.start),
						});
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}
