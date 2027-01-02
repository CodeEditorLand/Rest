//! # Rest::CLI::Parser::Registry::Exclude: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Exclude` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Exclude` flag.
pub static Const: Flag = Flag {
	Name: "Exclude",

	Short: Some('E'),

	Aliases: &["exclude"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
