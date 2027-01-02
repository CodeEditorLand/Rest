//! # Test::Build::Extension::Syntax::Has_Esm_Syntax: whether Text still carries static ESM syntax
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: parses Text as an ES module; real AST `import`/`export` declarations and `import.meta` count while comments, strings, template literals and dynamic `import(...)` are ignored; malformed text falls back to `Esm_Heuristic`.
//!
//! ## Limits
//!
//! - Conservative fallback keeps a broken conversion refused.

/// Whether `Text` still carries static ESM syntax.
///
/// The text is parsed as an ES module and only real AST `import`/`export`
/// declarations and `import.meta` count. Words inside comments, strings,
/// template literals (the API `module.test.ts` embeds an ESM `.mjs` fixture
/// template) and ordinary identifiers are ignored, and dynamic `import(...)`
/// is valid CommonJS. A malformed text falls back to the conservative line
/// scan so a broken conversion is still refused.
pub fn Fn(Text: &str) -> bool {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed: Syntactic::TypeScript::Oxc::Parser::ParserReturn =
		Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			Text,
			Syntactic::TypeScript::Oxc::SourceType::mjs(),
		);

	if !Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).is_empty()
		|| Parsed.fatal_error
	{
		return Esm_Heuristic(Text);
	}

	let mut Detector = Esm_Detector { Found: false };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Detector);

	Detector.Found
}

use super::Detector::State::Struct as Esm_Detector;
use super::Esm_Heuristic::Fn as Esm_Heuristic;
