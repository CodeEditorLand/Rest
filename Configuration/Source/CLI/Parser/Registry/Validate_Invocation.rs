//! # Rest::CLI::Parser::Registry::Validate_Invocation: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Validate_Invocation` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Validates a parsed Rest invocation token list against the registry:
/// registered verb, registered flags, closed values and required flags.
pub fn Fn(
	Verb_Name: &str,

	Arguments: &[&str],
) -> Result<(), String> {
	let Verb = Find(Verb_Name)
		.ok_or_else(|| format!("unknown Rest verb `{Verb_Name}`"))?;

	let mut Seen: Vec<&str> = Vec::new();

	let mut Index = 0usize;

	while Index < Arguments.len() {
		let Token = Arguments[Index];

		if !Token.starts_with("--") {
			return Err(format!(
				"unexpected Rest argument `{Token}` for verb `{Verb_Name}`"
			));
		}

		let Body = &Token[2..];

		let (Flag_Name, Inline_Value) = match Body.split_once('=') {
			Some((Name, Value)) => (Name, Some(Value)),

			None => (Body, None),
		};

		let Flag = Flag_Of(Verb_Name, Flag_Name).ok_or_else(|| {
			format!(
				"unregistered Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
			)
		})?;

		if Seen.contains(&Flag_Name) && !Flag.Flag.Multiple {
			return Err(format!(
				"Rest flag `--{Flag_Name}` for verb `{Verb_Name}` is not repeatable"
			));
		}

		Seen.push(Flag_Name);

		let mut Value = Inline_Value;

		if Value.is_none() {
			if let Some(Next) = Arguments.get(Index + 1) {
				if !Next.starts_with("--") {
					Value = Some(*Next);

					Index += 1;
				}
			}
		}

		if let Some(Value) = Value {
			if !Flag.Flag.Values.is_empty() && !Flag.Flag.Accepts(Value) {
				return Err(format!(
					"value `{Value}` is not accepted by Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
				));
			}
		}

		Index += 1;
	}

	for Each in Verb.Flags {
		if Each.Required && !Seen.contains(&Each.Flag.Name) {
			return Err(format!(
				"missing required Rest flag `--{}` for verb `{Verb_Name}`",
				Each.Flag.Name
			));
		}
	}

	Ok(())
}


use super::Find::Fn as Find;
use super::Flag_Of::Fn as Flag_Of;
use super::Flag::Struct as Flag;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
