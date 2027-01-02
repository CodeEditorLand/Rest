//! # Rest::CLI::Parser::Registry::JSX: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::JSX` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--JSX` flag.
pub static Const: Flag = Flag {
	Name: "JSX",

	Short: None,

	Aliases: &["jsx"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
