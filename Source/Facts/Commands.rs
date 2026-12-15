//! # Facts::Commands: the commands the source registers
//!
//! ## What this is
//!
//! Every `registerCommand('id', ...)` call in the pinned upstream source: the command
//! id, module, line, file digest and side.
//!
//! ## Why it exists
//!
//! Commands are part of the capability surface an Element must keep, route or decide.
//! Deriving them from source replaces hand-written lists (e.g. Mountain's command
//! bootstrap) and lets a coverage check compare the command table against the source.
//!
//! ## What it refuses
//!
//! - A command without a string-literal id: not a declared command.
//! - A file that does not parse: counted as skipped by the Scan, never guessed at.

use oxc_ast::ast::{Argument, CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};

/// Collect the registered commands from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,
	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Command::Type> {
	let mut Collector = Collector {
		Text,

		Out:Vec::new(),
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects `registerCommand('id')` calls (bare or via a registry member).
struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Command::Type>,
}

impl<'a> Collector<'a> {
	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommand",

			Expression::StaticMemberExpression(One) => One.property.name == "registerCommand",

			_ => false,
		}
	}

	fn Push(&mut self, Id:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1;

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
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			if let Some(Argument::StringLiteral(First)) = It.arguments.first() {
				if let Some(Id) = First.value.as_str() {
					self.Push(Id, It.span.start);
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
