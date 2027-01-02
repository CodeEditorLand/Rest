//! # Rest::CLI::Parser::Registry::Verb_Flag: one typed CLI registry type
//!
//! ## Contract
//!
//! - `Struct`: the former `Registry::Verb_Flag` struct verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One flag as one verb uses it.
pub struct Struct {
	/// The shared flag row.
	pub Flag: &'static Flag,

	/// The clap default for this verb, when the flag declares one.
	pub Default: Option<&'static str>,

	/// Whether clap requires the flag for this verb.
	pub Required: bool,
}


use super::Required::Fn as Required;
use super::Flag::Struct as Flag;

use std::fmt::Write as _;
