//! # Rest::CLI::Parser::Registry::DefineFile: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::DefineFile` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--DefineFile` flag.
pub static Const: Flag = Flag {
	Name: "DefineFile",

	Short: None,

	Aliases: &["definefile", "define-file"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
