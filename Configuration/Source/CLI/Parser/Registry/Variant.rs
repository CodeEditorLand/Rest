//! # Rest::CLI::Parser::Registry::Variant: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Variant` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Variant` flag.
pub static Const: Flag = Flag {
	Name: "Variant",

	Short: None,

	Aliases: &["variant"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
