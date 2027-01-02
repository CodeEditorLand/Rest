//! # Rest::CLI::Parser::Registry::Cursor: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Cursor` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Cursor` flag.
pub static Const: Flag = Flag {
	Name: "Cursor",

	Short: None,

	Aliases: &["cursor"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
