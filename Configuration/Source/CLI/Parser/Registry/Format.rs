//! # Rest::CLI::Parser::Registry::Format: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Format` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Format` flag.
pub static Const: Flag = Flag {
	Name: "Format",

	Short: None,

	Aliases: &["format"],

	Values: &["esm", "esmodule", "cjs", "commonjs", "iife", "umd"],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
