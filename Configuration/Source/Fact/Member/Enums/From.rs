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

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::Program;
use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::Struct as Collector;
