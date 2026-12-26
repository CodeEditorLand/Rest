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
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Lifecycle::StateFamily::Type> {

	let mut Collector = Collector { Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

use oxc_ast_visit::Visit;

use super::Collector::Struct as Collector;
