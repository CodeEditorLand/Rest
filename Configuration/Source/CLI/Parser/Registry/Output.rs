//! # Rest::CLI::Parser::Registry::Output: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Output` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Output` flag.
pub static Const: Flag = Flag {
	Name: "Output",

	Short: Some('o'),

	Aliases: &["output"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
