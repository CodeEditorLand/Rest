//! # Rest::CLI::Parser::Registry::Flag_Names: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Flag_Names` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Every registered long flag name of one verb.
#[must_use]
pub fn Fn(Verb_Name: &str) -> Option<Vec<&'static str>> {
	Flags_Of(Verb_Name)
		.map(|Flags| Flags.iter().map(|Each| Each.Flag.Name).collect())
}


use super::Flags_Of::Fn as Flags_Of;

use std::fmt::Write as _;
