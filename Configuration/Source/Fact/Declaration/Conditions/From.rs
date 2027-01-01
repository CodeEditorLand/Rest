//! # Fact::Declaration::Conditions::From: collect the condition sites from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Contract::Condition::Type>`: records
//!   every `isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative`
//!   identifier reference and `process.platform` member read, with `Kind`,
//!   `Expression` and `Line`.
//!
//! ## Limits
//!
//! - `Module`, `Side` and `SourceSHA256` are left empty; only `Kind`,
//!   `Expression`, `Line` and `Derivation` are filled.

/// Collect the condition sites from one parsed program.
pub(crate) fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Contract::Condition::Type> {
	let mut Collector = Collector { Out: Vec::new(), Text };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::ConditionsCollectorRow as Collector;
