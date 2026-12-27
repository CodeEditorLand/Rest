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

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::Program;
use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::Struct as Collector;
