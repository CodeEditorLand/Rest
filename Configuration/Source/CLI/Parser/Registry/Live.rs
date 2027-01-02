//! # Rest::CLI::Parser::Registry::Live: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Live` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Live` flag.
pub static Const: Flag = Flag {
	Name: "Live",

	Short: None,

	Aliases: &["live"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
