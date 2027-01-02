//! # Rest::CLI::Parser::Registry::Out: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Out` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Out` flag.
pub static Const: Flag = Flag {
	Name: "Out",

	Short: Some('o'),

	Aliases: &["out"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
