//! # Rest::CLI::Parser::Registry::Bash: one private CLI registry helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Bash` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// The bash completion script.
pub(super) fn Fn() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("# Generated from CLI::Parser::Registry by `Rest Completions --Shell bash`.\n");

	Buffer.push_str("_Rest_complete() {\n");

	Buffer.push_str("\tlocal cur prev verb flags\n");

	Buffer.push_str("\tcur=\"${COMP_WORDS[COMP_CWORD]}\"\n");

	Buffer.push_str("\tif [ \"$COMP_CWORD\" -eq 1 ]; then\n");

	let _ = write!(
		Buffer,
		"\t\tCOMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") )\n",
		Verb_Words()
	);

	Buffer.push_str("\t\treturn 0\n");

	Buffer.push_str("\tfi\n");

	Buffer.push_str("\tverb=\"${COMP_WORDS[1]}\"\n");

	Buffer.push_str("\tprev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n");

	Buffer.push_str("\tcase \"$verb\" in\n");

	for Verb in Verbs() {
		let _ = write!(
			Buffer,
			"\t\t{}) flags=\"{}\" ;;\n",
			Verb.Name,
			Flag_Words(Verb)
		);
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tcase \"$verb:$prev\" in\n");

	for Verb in Verbs() {
		for Each in Verb.Flags {
			if Each.Flag.Values.is_empty() {
				continue;
			}

			let _ = write!(
				Buffer,
				"\t\t{}:--{}) COMPREPLY=( $(compgen -W \"",
				Verb.Name, Each.Flag.Name
			);

			for (Index, Value) in Each.Flag.Values.iter().enumerate() {
				if Index > 0 {
					let _ = write!(Buffer, " ");
				}

				let _ = write!(Buffer, "{Value}");
			}

			let _ = write!(Buffer, "\" -- \"$cur\") ); return 0 ;;\n");
		}
	}

	Buffer.push_str("\tesac\n");

	Buffer.push_str("\tCOMPREPLY=( $(compgen -W \"$flags\" -- \"$cur\") )\n");

	Buffer.push_str("}\n");

	Buffer.push_str("complete -F _Rest_complete Rest\n");

	Buffer
}


use super::Verbs::Fn as Verbs;
use super::Verb_Words::Fn as Verb_Words;
use super::Flag_Words::Fn as Flag_Words;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
