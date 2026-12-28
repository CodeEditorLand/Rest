//! # Fact::Declaration::Channels::From: collect registered channels from one program
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program) -> Vec<Store::Contract::Channel::Type>`: collects
//!   `registerChannel(<Key>, <handler>)` rows from one parsed program.
//!
//! ## Limits
//!
//! - Delegates to `From_With` with the default fact kinds and an empty enum
//!   table.

/// Collect the registered channels from one parsed program.
pub fn Fn<'a>(
	Text:&'a str,

	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,
) -> Vec<Store::Contract::Channel::Type> {

	From_With::Fn(
		Text,

		Program,

		crate::Fact::Analysis::Kinds::Static::Fn(),

		&bbtree::unsync::BBTreeMap::new(),
	)
}

use super::From_With;
