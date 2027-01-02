//! # Rest::CLI::Parser::Registry::Target: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Target` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Target` flag.
pub static Const: Flag = Flag {
	Name: "Target",

	Short: None,

	Aliases: &["target"],

	Values: &[],

	Suggestions: &[
		"esnext", "es2022", "es2021", "es2020", "es2019", "es2018", "es2017",
		"es2016", "es2015",
	],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
