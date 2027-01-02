//! # Rest::CLI::Parser::Registry::Alias: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Alias` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Alias` flag.
pub static Const: Flag = Flag {
	Name: "Alias",

	Short: None,

	Aliases: &["alias"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
