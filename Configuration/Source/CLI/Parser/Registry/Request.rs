//! # Rest::CLI::Parser::Registry::Request: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Request` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Request` flag.
pub static Const: Flag = Flag {
	Name: "Request",

	Short: Some('r'),

	Aliases: &["request"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
