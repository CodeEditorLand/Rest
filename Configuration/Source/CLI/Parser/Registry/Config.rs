//! # Rest::CLI::Parser::Registry::Config: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Config` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Config` flag.
pub static Const: Flag = Flag {
	Name: "Config",

	Short: Some('c'),

	Aliases: &["config"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
