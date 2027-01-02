//! # Rest::CLI::Parser::Registry::Platform: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Platform` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Platform` flag.
pub static Const: Flag = Flag {
	Name: "Platform",

	Short: None,

	Aliases: &["platform"],

	Values: &["node", "browser", "neutral"],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
