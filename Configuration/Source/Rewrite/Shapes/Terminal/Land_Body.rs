//! # Rewrite::Shapes::Terminal::Land_Body


/// The method text from the compiled `Terminal/Body` program, read live when a
/// watch session wrote it, else the embedded copy.
pub(crate) fn Fn() -> Option<String> {
	let Program = crate::Rewrite::Contract::Live_Compiled::Fn(
		"Program",
		"Terminal/Body",
		Land_Program_Embedded,
	);

	let Start = Program.find(Signature)?;

	let End = Block_End(&Program, Start)?;

	Some(Program[Start..End].to_string())
}

use crate::Rewrite::Shapes::Terminal::Signature::Const as Signature;
use crate::Rewrite::Shapes::Terminal::Land_Program_Embedded::Const as Land_Program_Embedded;
use crate::Rewrite::Shapes::Terminal::Block_End::Fn as Block_End;
