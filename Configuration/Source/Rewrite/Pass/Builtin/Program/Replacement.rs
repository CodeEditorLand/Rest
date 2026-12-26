//! # Rewrite::Pass::Builtin::Program::Replacement

/// The method text from the compiled `Builtin/Scanner` program.
pub(crate) fn Fn() -> Option<String> {

	let Program = Scanner_Program();

	let Start = Program.find(Signature)?;

	let End = Block_End(&Program, Start)?;

	Some(Program[Start..End].to_string())
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Builtin::{
	Constants::Signature::Const as Signature,
	Program::{
		Block_End::Fn as Block_End,
		Scanner_Program::Fn as Scanner_Program,
	},
};
