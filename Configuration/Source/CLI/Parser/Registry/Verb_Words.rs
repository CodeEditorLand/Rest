//! # Rest::CLI::Parser::Registry::Verb_Words: one private CLI registry helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Verb_Words` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// The verb spellings in one space-separated word list.
pub(super) fn Fn() -> String {
	let mut Words = String::new();

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Words, " ");
		}

		let _ = write!(Words, "{}", Each.Name);
	}

	Words
}


use super::Verbs::Fn as Verbs;

use std::fmt::Write as _;
