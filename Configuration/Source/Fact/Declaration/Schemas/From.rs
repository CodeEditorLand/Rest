//! # Fact::Declaration::Schemas::From: collect the declaration schemas from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>) -> Vec<Store::Contract::Schema::Type>`: every
//!   top-level interface, type alias, class or enum declaration with name,
//!   kind, line, members, heritage names and holes.
//!
//! ## Limits
//!
//! - Leaves `ID`, `Module`, `Side` and `SourceSHA256` empty or `None` for the
//!   scan to fill.

/// Collect the declaration schemas from one parsed program.
pub(crate) fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Contract::Schema::Type> {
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

use super::Collector::SchemasCollectorRow as Collector;
