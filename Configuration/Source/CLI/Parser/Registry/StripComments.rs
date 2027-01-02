//! # Rest::CLI::Parser::Registry::StripComments: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::StripComments` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--StripComments` flag.
pub static Const: Flag = Flag {
	Name: "StripComments",

	Short: None,

	Aliases: &["stripcomments", "strip-comments"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
