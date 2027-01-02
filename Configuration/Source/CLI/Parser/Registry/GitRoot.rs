//! # Rest::CLI::Parser::Registry::GitRoot: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::GitRoot` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--GitRoot` flag.
pub static Const: Flag = Flag {
	Name: "GitRoot",

	Short: None,

	Aliases: &["gitroot", "git-root"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
