//! # Fact::Member::Enums::From: collect enum members from one parsed program
//!
//! ## Contract
//!
//! - `Fn(&Program) -> Vec<(String, String)>`: every `TSEnumDeclaration` member
//!   whose initializer is a string literal, as `(Enum.Member, value)` pairs in
//!   declaration order.
//!
//! ## Limits
//!
//! - Numeric and computed members are skipped; no constant evaluation.

/// Collect the string-valued enum members of one parsed program as
/// `(Enum.Member, value)` pairs, in declaration order.
pub fn Fn<'a>(Program:&Program<'a>) -> Vec<(String, String)> {

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

use oxc_ast::ast::Program;

use oxc_ast_visit::Visit;

use super::Collector::Struct as Collector;
