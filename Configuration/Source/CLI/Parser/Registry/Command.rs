//! # Rest::CLI::Parser::Registry::Command: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Command` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Projects one typed Rest invocation from the registry; refuses an unknown
/// verb, an unregistered flag, a rejected closed value or a missing required
/// flag.
pub fn Fn(
	Verb_Name: &str,

	Arguments: &[(&str, Option<&str>)],
) -> Result<Vec<String>, String> {
	let Verb = Find(Verb_Name)
		.ok_or_else(|| format!("unknown Rest verb `{Verb_Name}`"))?;

	let mut Seen: Vec<&str> = Vec::new();

	let mut Out_Values: Vec<String> =
		Vec::with_capacity(1 + Arguments.len() * 2);

	Out_Values.push(Verb.Name.to_string());

	for &(Flag_Name, Value) in Arguments {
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

		if !Seen.contains(&Flag_Name) {
			Seen.push(Flag_Name);
		}

		Out_Values.push(format!("--{Flag_Name}"));

		if let Some(Value) = Value {
			if !Flag.Flag.Accepts(Value) {
				return Err(format!(
					"value `{Value}` is not accepted by Rest flag `--{Flag_Name}` for verb `{Verb_Name}`"
				));
			}

			Out_Values.push(Value.to_string());
		}
	}

	for Each in Verb.Flags {
		if Each.Required && !Seen.contains(&Each.Flag.Name) {
			return Err(format!(
				"missing required Rest flag `--{}` for verb `{Verb_Name}`",
				Each.Flag.Name
			));
		}
	}

	Ok(Out_Values)
}


use super::Find::Fn as Find;
use super::Flag_Of::Fn as Flag_Of;
use super::Flag::Struct as Flag;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
