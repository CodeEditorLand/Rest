//! # Rest::CLI::Parser::Registry::KeepNames: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::KeepNames` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--KeepNames` flag.
pub static Const: Flag = Flag {
	Name: "KeepNames",

	Short: None,

	Aliases: &["keepnames", "keep-names"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
