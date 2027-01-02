//! # Rest::CLI::Parser::Registry::Verb_Names: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Verb_Names` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Every registered Rest verb spelling.
#[must_use]
pub fn Fn() -> Vec<&'static str> {
	Verbs().iter().map(|Each| Each.Name).collect()
}


use super::Verbs::Fn as Verbs;

use std::fmt::Write as _;
