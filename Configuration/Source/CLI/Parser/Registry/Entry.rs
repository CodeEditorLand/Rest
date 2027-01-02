//! # Rest::CLI::Parser::Registry::Entry: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Entry` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Entry` flag.
pub static Const: Flag = Flag {
	Name: "Entry",

	Short: Some('e'),

	Aliases: &["entry"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
