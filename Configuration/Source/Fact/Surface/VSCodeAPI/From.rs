//! # Fact::Surface::VSCodeAPI::From: collect the `vscode.<namespace>.<member>` reads
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>, <Relative>) ->
//!   Vec<Store::Inventory::Surface::Type>`: every `vscode.<namespace>.<member>`
//!   member read as a `Store::Inventory::Surface` row with plane
//!   `RendererExtHost`, mechanism `vscode-api`, key `<namespace>.<member>` and
//!   source `<Relative>:<line>`.
//!
//! ## Limits
//!
//! - Leaves `Owner` empty and `Provider` `Unknown`; `Method` and `Signature`
//!   are empty.

/// Collect the `vscode.<namespace>.<member>` reads from one parsed program.
pub fn Fn(
	Text: &str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Relative: &str,
) -> Vec<Store::Inventory::Surface::Type> {
	let mut Collector = Collector {
		Lines:
			crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow::New(
				Text,
			),

		Out: Vec::new(),

		Relative,

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::VSCodeAPICollectorRow as Collector;
