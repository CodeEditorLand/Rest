//! # Rest::CLI::Parser::Registry::PowerShell: one private CLI registry helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::PowerShell` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// The PowerShell completion script.
pub(super) fn Fn() -> String {
	let mut Buffer = String::new();

	Buffer.push_str("# Generated from CLI::Parser::Registry by `Rest Completions --Shell powershell`.\n");

	Buffer.push_str(
		"Register-ArgumentCompleter -Native -CommandName Rest -ScriptBlock {\n",
	);

	Buffer.push_str("\tparam($wordToComplete, $commandAst, $cursorPosition)\n");

	Buffer.push_str("\t$tokens = @($commandAst.CommandElements | ForEach-Object { $_.Extent.Text })\n");

	Buffer.push_str("\tif ($tokens.Count -le 2) {\n");

	let _ = write!(Buffer, "\t\t$candidates = @(");

	for (Index, Each) in Verbs().iter().enumerate() {
		if Index > 0 {
			let _ = write!(Buffer, ", ");
		}

		let _ = write!(Buffer, "'{}'", Each.Name);
	}

	let _ = write!(Buffer, ")\n");

	Buffer.push_str("\t} else {\n");

	Buffer.push_str("\t\t$verb = $tokens[1]\n");

	Buffer.push_str("\t\tswitch ($verb) {\n");

	for Verb in Verbs() {
		let _ = write!(Buffer, "\t\t\t'{}' {{ $candidates = @(", Verb.Name);

		for (Index, Each) in Verb.Flags.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Buffer, ", ");
			}

			let _ = write!(Buffer, "'--{}'", Each.Flag.Name);
		}

		let _ = write!(Buffer, ") }}\n");
	}

	Buffer.push_str("\t\t\tdefault { $candidates = @() }\n");

	Buffer.push_str("\t\t}\n");

	Buffer.push_str("\t}\n");

	Buffer.push_str("\t$candidates | Where-Object { $_ -like \"$wordToComplete*\" } | ForEach-Object {\n");

	Buffer.push_str("\t\t[System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n");

	Buffer.push_str("\t}\n");

	Buffer.push_str("}\n");

	Buffer
}


use super::Verbs::Fn as Verbs;
use super::Verb::Struct as Verb;

use std::fmt::Write as _;
