//! # Fact::Declaration::Services::From: collect service declarations from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Program>) -> (Vec<Store::Contract::Service::Type>,
//!   BBTreeSet<String>)`: every `createDecorator<T>('id')` binding with id,
//!   symbol, type, line and resolution evidence, plus the referenced identifier
//!   names.
//!
//! ## Limits
//!
//! - Delegates to `From_With` with the default fact kinds.

/// Collect the service declarations and referenced identifier names from one
/// parsed program.
pub fn Fn<'a>(
	Text: &'a str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> (Vec<Store::Contract::Service::Type>, BBTreeSet<String>) {
	From_With::Fn(Text, Program, crate::Fact::Analysis::Kinds::Static::Fn())
}

use bbtree::unsync::BBTreeSet;

use super::From_With;
