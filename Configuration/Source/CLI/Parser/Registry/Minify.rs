//! # Rest::CLI::Parser::Registry::Minify: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Minify` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Minify` flag.
pub static Const: Flag = Flag {
	Name: "Minify",

	Short: None,

	Aliases: &["minify"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
