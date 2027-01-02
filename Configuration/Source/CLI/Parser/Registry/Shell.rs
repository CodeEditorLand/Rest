//! # Rest::CLI::Parser::Registry::Shell: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Shell` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Shell` flag.
pub static Const: Flag = Flag {
	Name: "Shell",

	Short: None,

	Aliases: &["shell"],

	Values: &["bash", "zsh", "powershell"],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
