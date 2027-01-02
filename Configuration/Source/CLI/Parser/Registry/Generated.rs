//! # Rest::CLI::Parser::Registry::Generated: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Generated` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Generated` flag.
pub static Const: Flag = Flag {
	Name: "Generated",

	Short: None,

	Aliases: &["generated"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
