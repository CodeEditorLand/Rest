//! # Rest::CLI::Parser::Registry::Flag_Words: one private CLI registry helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Flag_Words` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// One verb's long flag spellings in one space-separated word list.
pub(super) fn Fn(Verb: &Verb) -> String {
	let mut Words = String::new();

	for (Index, Each) in Verb.Flags.iter().enumerate() {
		if Index > 0 {
			let _ = write!(Words, " ");
		}

		let _ = write!(Words, "--{}", Each.Flag.Name);
	}

	Words
}


use super::Verb::Struct as Verb;

use std::fmt::Write as _;
