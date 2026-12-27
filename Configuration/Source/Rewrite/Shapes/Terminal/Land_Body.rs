//! # Rewrite::Shapes::Terminal::Land_Body

/// The method text from the compiled `Terminal/Body` program, read live when a
/// watch session wrote it, else the embedded copy.
///
/// The method is located by name in the OXC AST and its full source span is
/// returned, so no brace matching or text signature search is involved.
pub(crate) fn Fn() -> Option<String> {
	let Program = crate::Rewrite::Contract::Live_Compiled::Fn(
		"Program",
		"Terminal/Body",
		Land_Program_Embedded,
	);

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Program,
		SourceType::ts().with_commonjs(true),
	);

	if Parsed.diagnostics.has_errors() {
		return None;
	}

	let (Start, End) = crate::Rewrite::Ast::Method_Span::Fn(
		&Parsed.program,
		"_connectToDirectProxy",
	)?;

	Program.get(Start..End).map(str::to_string)
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Rewrite::Shapes::Terminal::{
	Land_Program_Embedded::Const as Land_Program_Embedded,
	Signature::Const as Signature,
};
