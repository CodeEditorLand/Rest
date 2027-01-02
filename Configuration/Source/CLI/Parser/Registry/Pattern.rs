//! # Rest::CLI::Parser::Registry::Pattern: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Pattern` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Pattern` flag.
pub static Const: Flag = Flag {
	Name: "Pattern",

	Short: None,

	Aliases: &["pattern"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
