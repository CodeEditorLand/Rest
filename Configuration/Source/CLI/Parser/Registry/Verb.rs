//! # Rest::CLI::Parser::Registry::Verb: one typed CLI registry type
//!
//! ## Contract
//!
//! - `Struct`: the former `Registry::Verb` struct verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One Rest verb.
pub struct Struct {
	/// The command spelling.
	pub Name: &'static str,

	/// The one-line help description.
	pub Description: &'static str,

	/// Every long flag the verb declares.
	pub Flags: &'static [Verb_Flag],

	/// The positional argument names, in declaration order.
	pub Positionals: &'static [&'static str],
}


use super::Verb_Flag::Struct as Verb_Flag;

use std::fmt::Write as _;
