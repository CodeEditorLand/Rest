//! # Rest::CLI::Parser::Registry::Compile_Script_Command: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Compile_Script_Command` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Projects one shell command line for `Rest Compile` from the registry rows.
pub fn Fn(
	Input_Path: &str,

	Output_Path: &str,
) -> Result<String, String> {
	let Args = Compile_Command(Input_Path, Output_Path)?;

	Ok(format!("\"$Rest\" {}", Args.join(" ")))
}


use super::Compile_Command::Fn as Compile_Command;

use std::fmt::Write as _;
