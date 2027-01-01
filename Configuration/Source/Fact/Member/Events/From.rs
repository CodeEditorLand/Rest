//! # Fact::Member::Events::From: collect the `onDid*` events from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Lifecycle::Event::Type>`: every
//!   `onDid*` or `onWill*` property or method declared directly on a named
//!   interface or class body, with the owning `Service`, `Name`, `Signature`
//!   slice and `Line`.
//!
//! ## Limits
//!
//! - `Module` is left empty; only `Line`, `Name`, `Service` and `Signature` are
//!   filled.

/// Collect the `onDid*` events from one parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Lifecycle::Event::Type> {
	let mut Collector =
		Collector { Out: Vec::new(), Service: String::new(), Text, Depth: 0 };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::EventsCollectorRow as Collector;
