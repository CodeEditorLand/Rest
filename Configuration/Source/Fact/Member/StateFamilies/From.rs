//! # Fact::Member::StateFamilies::From: collect the state enums from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>) -> Vec<Store::Lifecycle::StateFamily::Type>`: every
//!   `const enum` whose name ends with `State`, `Phase`, `Kind`, `Reason`,
//!   `Mode` or `Constants`, with member names, line and name.
//!
//! ## Limits
//!
//! - Does not filter test fixtures; leaves `Module` empty for the scan to fill.

/// Collect the state enums from one parsed program.
pub(crate) fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Lifecycle::StateFamily::Type> {
	let mut Collector = Collector { Out: Vec::new(), Text };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::StateFamiliesCollectorRow as Collector;
