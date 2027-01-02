//! # Rest::CLI::Parser::Registry::UseDefineForClassFields: one authored CLI registry flag row
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::UseDefineForClassFields` static `Flag` row verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The `--UseDefineForClassFields` flag.
pub static Const: Flag = Flag {
	Name: "UseDefineForClassFields",

	Short: None,

	Aliases: &["usedefineforclassfields", "use-define-for-class-fields"],

	Values: &[],

	Suggestions: &[],

	Multiple: false,
};


use super::Flag::Struct as Flag;

use std::fmt::Write as _;
