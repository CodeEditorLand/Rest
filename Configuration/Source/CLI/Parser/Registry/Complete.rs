//! # Rest::CLI::Parser::Registry::Complete: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Complete` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Completion candidates for one verb's flag prefix, in registry order.
pub fn Fn(Verb: &str, Prefix: &str) -> Vec<String> {
	let mut Buffer: Vec<String> = Vec::new();

	for Each in Flags_Of(Verb).unwrap_or(&[]) {
		let Candidate = format!("--{}", Each.Flag.Name);

		if Candidate.starts_with(Prefix) && !Buffer.contains(&Candidate) {
			Buffer.push(Candidate);
		}
	}

	Buffer
}


use super::Flags_Of::Fn as Flags_Of;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
