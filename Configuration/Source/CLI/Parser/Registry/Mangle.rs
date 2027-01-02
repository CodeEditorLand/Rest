//! # Rest::CLI::Parser::Registry::Mangle: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Mangle` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Mangle` flag.
pub static Const: Flag = Flag {
	Name: "Mangle",

	Short: None,

	Aliases: &["mangle"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
