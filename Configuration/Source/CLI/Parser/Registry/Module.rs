//! # Rest::CLI::Parser::Registry::Module: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Module` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--Module` flag.
pub static Const: Flag = Flag {
	Name: "Module",

	Short: None,

	Aliases: &["module"],

	Values: &[],

	Suggestions: &[
		"esmodule", "esm", "esnext", "es", "nodenext", "node16", "node18",
		"node20", "commonjs", "amd", "umd", "none",
	],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
