//! # Rest::CLI::Parser::Registry::Flag: one typed CLI registry type (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Registry::Flag` struct and impl methods verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One long flag of the Rest command surface.
pub struct Struct {
	/// The long spelling without the leading `--`.
	pub Name: &'static str,

	/// The single-letter spelling, when the flag declares one.
	pub Short: Option<char>,

	/// Every lower-case alias the flag accepts.
	pub Aliases: &'static [&'static str],

	/// The closed set of accepted values; empty when the flag takes a
	/// free-form value.
	pub Values: &'static [&'static str],

	/// Completion candidates for a free-form flag; never used to reject.
	pub Suggestions: &'static [&'static str],

	/// Whether the flag may be repeated.
	pub Multiple: bool,
}

impl Struct {
	/// Whether `Value` is accepted by the flag's closed set (case-insensitive
	/// like the verb's own validation). A free-form flag accepts every value.
	pub fn Accepts(&self, Value: &str) -> bool {
		match self.Values.is_empty() {
			true => true,

			false => {
				self.Values.iter().any(|Each| Each.eq_ignore_ascii_case(Value))
			},
		}
	}

	/// Completion candidates for `Prefix`, in row order, without duplicates.
	pub fn Complete(&self, Prefix: &str) -> Vec<&'static str> {
		let mut Buffer: Vec<&'static str> = Vec::new();

		for Candidate in self.Values.iter().chain(self.Suggestions.iter()) {
			if Candidate.starts_with(Prefix) && !Buffer.contains(Candidate) {
				Buffer.push(*Candidate);
			}
		}

		Buffer
	}
}


use super::Complete::Fn as Complete;

use std::fmt::Write as _;
