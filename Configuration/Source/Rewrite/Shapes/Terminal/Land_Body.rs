//! # Rewrite::Shapes::Terminal::Land_Body: the method text from the compiled `Terminal/Body` program, read live when a watch session wrote it, else the embedded copy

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

	static CACHE: LazyLock<Mutex<Option<(String, Option<String>)>>> =
		LazyLock::new(|| Mutex::new(None));

	let mut Cached =
		CACHE.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some((Source, Result)) = Cached.as_ref() {
		if Source == &Program {
			return Result.clone();
		}
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Program,
		SourceType::ts().with_commonjs(true),
	);

	if Parsed.diagnostics.has_errors() {
		*Cached = Some((Program, None));

		return None;
	}

	let Result = crate::Rewrite::Ast::Method_Span::Fn(
		&Parsed.program,
		"_connectToDirectProxy",
	)
	.and_then(|(Start, End)| Program.get(Start..End).map(str::to_string));

	*Cached = Some((Program, Result.clone()));

	Result
}

use std::sync::{LazyLock, Mutex};

use Syntactic::TypeScript::Oxc::{Allocator, SourceType};

use crate::Rewrite::Shapes::Terminal::{
	Land_Program_Embedded::Const as Land_Program_Embedded,
	Signature::Const as Signature,
};
