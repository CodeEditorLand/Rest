//! # Rest::CLI::Parser::Registry::Input: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Input` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Input` flag.
pub static Const: Flag = Flag {
	Name: "Input",

	Short: Some('i'),

	Aliases: &["input"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
