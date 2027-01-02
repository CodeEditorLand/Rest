//! # Rest::CLI::Parser::Registry::Validate: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Validate` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Structural findings of the registry; empty when every row is valid.
pub fn Fn() -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let mut Seen_Verbs: Vec<&str> = Vec::new();

	for Verb in Verbs() {
		if Verb.Name.is_empty() {
			Findings.push(String::from("verb with empty name"));

			continue;
		}

		if Seen_Verbs.contains(&Verb.Name) {
			Findings.push(format!("duplicate verb `{}`", Verb.Name));
		}

		Seen_Verbs.push(Verb.Name);

		if Verb.Description.is_empty() {
			Findings.push(format!("verb `{}` has no description", Verb.Name));
		}

		let mut Seen_Flags: Vec<&str> = Vec::new();

		let mut Seen_Shorts: Vec<char> = Vec::new();

		for Each in Verb.Flags {
			let Flag = Each.Flag;

			if Flag.Name.is_empty() {
				Findings.push(format!(
					"verb `{}` has a flag with an empty name",
					Verb.Name
				));

				continue;
			}

			if Seen_Flags.contains(&Flag.Name) {
				Findings.push(format!(
					"verb `{}` repeats flag `--{}`",
					Verb.Name, Flag.Name
				));
			}

			Seen_Flags.push(Flag.Name);

			if let Some(Short) = Flag.Short {
				if Seen_Shorts.contains(&Short) {
					Findings.push(format!(
						"verb `{}` repeats short `-{Short}`",
						Verb.Name
					));
				}

				Seen_Shorts.push(Short);
			}

			for Alias_Name in Flag.Aliases {
				if Alias_Name.is_empty()
					|| Alias_Name == &Flag.Name
					|| Seen_Flags.contains(Alias_Name)
				{
					Findings.push(format!(
						"verb `{}` flag `--{}` has invalid alias `{Alias_Name}`",
						Verb.Name, Flag.Name
					));
				}
			}

			for (Index, Value) in Flag.Values.iter().enumerate() {
				if Value.is_empty() {
					Findings.push(format!(
						"verb `{}` flag `--{}` has an empty value",
						Verb.Name, Flag.Name
					));
				}

				if Flag.Values[..Index].contains(Value) {
					Findings.push(format!(
						"verb `{}` flag `--{}` repeats value `{Value}`",
						Verb.Name, Flag.Name
					));
				}
			}

			if let Some(Default) = Each.Default {
				if !Flag.Accepts(Default) {
					Findings.push(format!(
						"verb `{}` flag `--{}` default `{Default}` is not \
						 an accepted value",
						Verb.Name, Flag.Name
					));
				}
			}

			if Each.Required && Each.Default.is_some() {
				Findings.push(format!(
					"verb `{}` flag `--{}` is required but declares a default",
					Verb.Name, Flag.Name
				));
			}
		}

		for Positional in Verb.Positionals {
			if Positional.is_empty() {
				Findings.push(format!(
					"verb `{}` has an empty positional name",
					Verb.Name
				));
			}
		}
	}

	Findings
}


use super::Verbs::Fn as Verbs;
use super::Flag::Struct as Flag;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
