//! # Fact::Analysis::Mine::From: collect the callee motifs of one parsed program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Hit::MineHitRow>`: every call expression
//!   whose callee is an identifier or member property, whose name is not noise
//!   and whose first argument is a string literal or object expression, with
//!   its line.
//!
//! ## Limits
//!
//! - A motif is only a callee name and line.

/// Collect the callee motifs of one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<super::Hit::MineHitRow> {
	let mut Collector = Collector {
		Lines:
			crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow::New(
				Text,
			),

		Out: Vec::new(),

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::MineCollectorRow as Collector;
