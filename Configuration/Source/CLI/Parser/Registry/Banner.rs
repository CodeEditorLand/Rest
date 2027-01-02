//! # Rest::CLI::Parser::Registry::Banner: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Banner` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Banner` flag.
pub static Const: Flag = Flag {
	Name: "Banner",

	Short: None,

	Aliases: &["banner"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
