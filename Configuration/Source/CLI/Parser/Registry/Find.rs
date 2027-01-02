//! # Rest::CLI::Parser::Registry::Find: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Find` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Look up one verb by its command spelling.
pub fn Fn(Name: &str) -> Option<&'static Verb> {
	Verbs().iter().find(|Each| Each.Name == Name)
}


use super::Verbs::Fn as Verbs;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
