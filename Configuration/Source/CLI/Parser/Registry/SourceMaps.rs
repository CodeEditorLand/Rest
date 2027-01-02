//! # Rest::CLI::Parser::Registry::SourceMaps: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::SourceMaps` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--SourceMaps` flag.
pub static Const: Flag = Flag {
	Name: "SourceMaps",

	Short: None,

	Aliases: &["sourcemaps", "source-maps"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
