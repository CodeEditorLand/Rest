//! # Rest::CLI::Parser::Registry::External: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::External` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--External` flag.
pub static Const: Flag = Flag {
	Name: "External",

	Short: None,

	Aliases: &["external"],

	Values: &[],

	Suggestions: &[],

	Multiple: true,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
