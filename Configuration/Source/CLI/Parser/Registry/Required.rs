//! # Rest::CLI::Parser::Registry::Required: one private const-constructor helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Required` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

pub(super) const fn Fn(Flag: &'static Flag) -> Verb_Flag {
	Verb_Flag { Flag, Default: None, Required: true }
}


use super::Flag::Struct as Flag;
use super::Verb_Flag::Struct as Verb_Flag;

use std::fmt::Write as _;
