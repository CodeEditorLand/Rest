//! # Fact::Declaration::Commands::From: collect the registered commands from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Contract::Command::Type>`: collects command
//!   ids only from `registerCommand('id', ...)` and
//!   `registerCommandAlias('alias', ...)` calls (bare or member), each with the
//!   line of the call.
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSha256` are left empty; only `ID`, `Line` and
//!   `Derivation` are filled.

use bbtree::unsync::BBTreeMap;
use oxc_ast_visit::Visit;

use super::Collector::Struct as Collector;

/// Collect the registered commands from one parsed program.
pub fn Fn<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Contract::Command::Type> {
	let mut Collector =
		Collector { Consts:BBTreeMap::new(), Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}
