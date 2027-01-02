//! # Rest::CLI::Parser::Registry::Flag_Of: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Flag_Of` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// One flag of one verb, or `None` when either is not registered.
pub fn Fn(Verb: &str, Name: &str) -> Option<&'static Verb_Flag> {
	Flags_Of(Verb)?.iter().find(|Each| Each.Flag.Name == Name)
}


use super::Flags_Of::Fn as Flags_Of;
use super::Verb_Flag::Struct as Verb_Flag;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
