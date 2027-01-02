//! # Rest::CLI::Parser::Registry::Define: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Define` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Define` flag.
pub static Const: Flag = Flag {
	Name: "Define",

	Short: None,

	Aliases: &["define"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
