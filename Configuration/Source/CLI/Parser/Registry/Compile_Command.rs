//! # Rest::CLI::Parser::Registry::Compile_Command: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Compile_Command` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Projects the canonical `Rest Compile` invocation for one input/output pair.
pub fn Fn(
	Input_Path: &str,

	Output_Path: &str,
) -> Result<Vec<String>, String> {
	Command(
		Compile,
		&[
			(Input.Name, Some(Input_Path)),
			(Output.Name, Some(Output_Path)),
			(Parallel.Name, None),
		],
	)
}


use super::Command::Fn as Command;
use super::Compile::Const as Compile;
use super::Parallel::Const as Parallel;
use super::Output::Const as Output;
use super::Input::Const as Input;

use std::fmt::Write as _;
