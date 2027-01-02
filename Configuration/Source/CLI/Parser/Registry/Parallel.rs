//! # Rest::CLI::Parser::Registry::Parallel: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Parallel` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Parallel` flag.
pub static Const: Flag = Flag {
	Name: "Parallel",

	Short: Some('P'),

	Aliases: &["parallel"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
