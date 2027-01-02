//! # Rest::CLI::Parser::Registry::Port: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Port` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Port` flag.
pub static Const: Flag = Flag {
	Name: "Port",

	Short: None,

	Aliases: &["port"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
