//! # Rest::CLI::Parser::Registry::Zsh: one private CLI registry helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Zsh` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// The zsh completion script.
pub(super) fn Fn() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("#compdef Rest\n");

	Buffer.push_str(
		"# Generated from CLI::Parser::Registry by `Rest Completions --Shell zsh`.\n",
	);

	Buffer.push_str("_Rest() {\n");

	Buffer.push_str("\tlocal -a verbs flags\n");

	let _ = write!(Buffer, "\tverbs=(");

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Buffer, " ");
		}

		let _ = write!(Buffer, "{}", Each.Name);
	}

	let _ = write!(Buffer, ")\n");

	Buffer.push_str("\tif (( CURRENT == 2 )); then\n");

	Buffer.push_str("\t\t_describe 'verb' verbs\n");

	Buffer.push_str("\t\treturn\n");

	Buffer.push_str("\tfi\n");

	Buffer.push_str("\tlocal verb=$words[2]\n");

	Buffer.push_str("\tcase $verb in\n");

	for Verb in Verbs() {
		let _ = write!(
			Buffer,
			"\t\t{}) flags=({}) ;;\n",
			Verb.Name,
			Flag_Words(Verb)
		);
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tcase \"$verb:$words[CURRENT-1]\" in\n");

	for Verb in Verbs() {
		for Each in Verb.Flags {
			if Each.Flag.Values.is_empty() {
				continue;
			}

			let _ = write!(
				Buffer,
				"\t\t{}:--{}) _values '{}' ",
				Verb.Name,
				Each.Flag.Name,
				Each.Flag.Name.to_ascii_lowercase()
			);

			for (Index, Value) in Each.Flag.Values.iter().enumerate() {
				if Index > 0 {
					let _ = write!(Buffer, " ");
				}

				let _ = write!(Buffer, "{Value}");
			}

			let _ = write!(Buffer, " ;;\n");
		}
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\t_describe 'flag' flags\n");

	Buffer.push_str("}\n");

	Buffer.push_str("compdef _Rest Rest\n");

	Buffer
}


use super::Verbs::Fn as Verbs;
use super::Flag_Words::Fn as Flag_Words;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
