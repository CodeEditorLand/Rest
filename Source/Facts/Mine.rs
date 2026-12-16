//! # Facts::Mine: unclaimed AST motifs, counted in the same single pass
//!
//! ## What this is
//!
//! Every call expression's callee name (identifier or member property) with
//! its line, collected from the already-parsed program. The scan aggregates
//! them into `Mined` rows: how often a motif occurs, in how many modules, and
//! one sample. A motif no `FactKind` claims is a candidate fact kind; a
//! `Decision` promotes it or records `Ignore`.
//!
//! ## What it refuses
//!
//! - A call whose callee is not an identifier or a member property: no motif.

use oxc_ast::ast::{CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// One motif occurrence in one module.
pub struct Hit {
	pub Motif:String,
	pub Line:u32,
}

/// Collect the callee motifs of one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Hit> {
	let mut Collector = Collector { Text, Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,
	Out:Vec<Hit>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let Motif = match &It.callee {
			Expression::Identifier(One) => Some(One.name.to_string()),

			Expression::StaticMemberExpression(One) => {
				Some(One.property.name.to_string())
			},

			_ => None,
		};

		if let Some(Motif) = Motif {
			let Start = (It.span.start as usize).min(self.Text.len());

			let Line = self.Text[..Start]
				.bytes()
				.filter(|Each| *Each == b'\n')
				.count() as u32
				+ 1;

			self.Out.push(Hit { Motif, Line });
		}

		walk::walk_call_expression(self, It);
	}
}
