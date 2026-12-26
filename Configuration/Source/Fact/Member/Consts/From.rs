//! # Fact::Member::Consts::From: collect shaped constants from one parsed program
//!
//! ## Contract
//!
//! - `Fn(&Program) -> Vec<(String, String)>`: every `const NAME = 'literal'`
//!   declarator whose name is all-caps or shaped and whose initializer is a
//!   string literal (or a `TSAs` string literal), as `(NAME, value)` pairs in
//!   declaration order.
//!
//! ## Limits
//!
//! - No constant evaluation (template literals, concatenation, imports).

/// Collect the all-caps string constants of one parsed program as
/// `(NAME, value)` pairs, in declaration order.
pub fn Fn<'a>(Program:&Program<'a>) -> Vec<(String, String)> {

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(Program);

	Collector.Out
}

use oxc_ast::ast::Program;

use oxc_ast_visit::Visit;

use super::Collector::Struct as Collector;
