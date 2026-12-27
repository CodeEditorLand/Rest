//! # Rewrite::Pass::Builtin::Program::Replacement

/// The method text from the compiled `Builtin/Scanner` program.
///
/// The method is located by name in the OXC AST and its full source span is
/// returned; no brace matching or text signature search is involved.
pub(crate) fn Fn() -> Option<String> {
	let Program = Scanner_Program();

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
		"scanBuiltinExtensions",
	)?;

	Program.get(Start..End).map(str::to_string)
}

use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Rewrite::Pass::Builtin::{
	Constants::Signature::Const as Signature,
	Program::Scanner_Program::Fn as Scanner_Program,
};
