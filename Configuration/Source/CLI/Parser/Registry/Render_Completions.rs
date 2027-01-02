//! # Rest::CLI::Parser::Registry::Render_Completions: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Render_Completions` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Render the shell completion script for `Shell` from the registry rows.
///
/// # Errors
///
/// Returns a message naming the supported shells when `Shell` is not one of
/// `bash`, `zsh` or `powershell`.
pub fn Fn(Shell_Name: &str) -> Result<String, String> {
	match Shell_Name.to_ascii_lowercase().as_str() {
		"bash" => Ok(Bash()),

		"zsh" => Ok(Zsh()),

		"powershell" => Ok(PowerShell()),

		Other => {
			Err(format!(
				"unknown completion shell `{Other}` (bash, zsh, powershell)"
			))
		},
	}
}


use super::Bash::Fn as Bash;
use super::Zsh::Fn as Zsh;
use super::PowerShell::Fn as PowerShell;

use std::fmt::Write as _;
