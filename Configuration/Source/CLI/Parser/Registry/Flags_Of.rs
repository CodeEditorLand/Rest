//! # Rest::CLI::Parser::Registry::Flags_Of: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Flags_Of` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Every flag of one verb, or `None` when the verb is not registered.
pub fn Fn(Name: &str) -> Option<&'static [Verb_Flag]> {
	Find(Name).map(|Each| Each.Flags)
}


use super::Find::Fn as Find;
use super::Verb_Flag::Struct as Verb_Flag;

use std::fmt::Write as _;
