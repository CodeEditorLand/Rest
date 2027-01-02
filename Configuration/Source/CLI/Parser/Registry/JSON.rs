//! # Rest::CLI::Parser::Registry::JSON: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::JSON` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--JSON` flag.
pub static Const: Flag = Flag {
	Name: "JSON",

	Short: None,

	Aliases: &["json"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
