//! # Rest::CLI::Parser::Registry::Compile_Flag_Names: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Compile_Flag_Names` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Every registered `Compile` flag name.
#[must_use]
pub fn Fn() -> Vec<&'static str> {
	Flag_Names(Compile).unwrap_or_default()
}


use super::Flag_Names::Fn as Flag_Names;
use super::Compile::Const as Compile;

use std::fmt::Write as _;
