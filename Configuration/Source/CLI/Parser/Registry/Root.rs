//! # Rest::CLI::Parser::Registry::Root: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Root` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Root` flag.
pub static Const: Flag = Flag {
	Name: "Root",

	Short: Some('R'),

	Aliases: &["root"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
