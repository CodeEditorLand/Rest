//! # Compiler::Stage::Parse: one source text through parse, transform and generate
//!
//! ## Contract
//!
//! - `Compile(<Inputs>) -> Result<Generate::StageGenerateRow, anyhow::Error>`:
//!   creates an allocator, parses `Text` through the shared
//!   `Syntactic::TypeScript::Parse::Fn::Fn` boundary with
//!   `Classify::SourceType::Fn` (which delegates to the shared
//!   `Syntactic::TypeScript::SourceType::Fn::Fn` mapping), applies
//!   `Config.TypeScript` (false disables TypeScript parsing) and `Config.JSX`
//!   (true accepts JSX in any file) to the source type, transforms the program
//!   in place and generates the output in one scope.
//! - Under `RestReactorBuild`, `CompileRebased(<Inputs>, <Rebase>)` does the
//!   same but rewrites relative import/export specifiers that escape the rebase
//!   root on the parsed AST, using the same allocator, before the transform and
//!   code generation. That removes the separate full parse the text rebase
//!   otherwise performs.
//! - Refuses parse diagnostics: returns `Parse errors: ...` and no AST
//!   (mechanism: `Result` after the `diagnostics` check).
//! - Refuses transform or codegen errors: returns an `anyhow` error naming the
//!   stage (mechanism: `Try_Anyhow`/`?`).
//! - `MUST NOT` extend a lifetime: there is no `unsafe` and nothing escapes the
//!   allocator (mechanism: single function scope).
//!
//! ## Limits
//!
//! - `Config.Target` and `Config.Decorators` are not consulted here: OXC parses
//!   decorators unconditionally and the target is applied by the transform
//!   pass.
//!
//! Because the allocator must outlive the AST it owns; keeping all three stages
//! in one scope removes any lifetime extension.

/// Parse, transform and generate one source text.
///
/// # Errors
///
/// Returns an error when the parser reports diagnostics, or when the transform
/// or code generator fails.
pub fn Compile(
	Text: &str,

	FilePath: &str,

	Config: &Configuration::Stage::Parse::StageParse,

	Transform: &Configuration::Stage::Transform::StageTransform,

	Output: &std::path::Path,

	Generator: &Configuration::Stage::Generate::StageGenerateRowType,
) -> Result<Generate::StageGenerateRow, anyhow::Error> {
	CompileWith(Text, FilePath, Config, Transform, Output, Generator, None)
}

/// Parse, rebase escaping specifiers on the parsed AST, transform and generate
/// one source text in a single allocator scope.
///
/// # Errors
///
/// Returns an error when the parser reports diagnostics, or when the transform
/// or code generator fails.
#[cfg(feature = "RestReactorBuild")]
pub fn CompileRebased(
	Text: &str,

	FilePath: &str,

	Config: &Configuration::Stage::Parse::StageParse,

	Transform: &Configuration::Stage::Transform::StageTransform,

	Output: &std::path::Path,

	Generator: &Configuration::Stage::Generate::StageGenerateRowType,

	Rebase: &crate::Compiler::Lifecycle::Run::Rebase::Context::RebaseContextRow<
		'_,
	>,
) -> Result<Generate::StageGenerateRow, anyhow::Error> {
	CompileWith(
		Text,
		FilePath,
		Config,
		Transform,
		Output,
		Generator,
		Some(Rebase),
	)
}

/// The one parse/transform/generate scope both entry points share.
fn CompileWith(
	Text: &str,

	FilePath: &str,

	Config: &Configuration::Stage::Parse::StageParse,

	Transform: &Configuration::Stage::Transform::StageTransform,

	Output: &std::path::Path,

	Generator: &Configuration::Stage::Generate::StageGenerateRowType,

	Rebase: Option<
		&crate::Compiler::Lifecycle::Run::Rebase::Context::RebaseContextRow<'_>,
	>,
) -> Result<Generate::StageGenerateRow, anyhow::Error> {
	let Allocator = Allocator::default();

	let Base = crate::Classify::SourceType::Fn(FilePath);

	let Kind = Base
		.with_typescript(Base.is_typescript() && Config.TypeScript)
		.with_jsx(Base.is_jsx() || Config.JSX);

	let Return: ParserReturn =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Text, Kind);

	let Errors: Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(anyhow::anyhow!("Parse errors: {:?}", Errors));
		},
	}

	let mut Program = Return.program;

	// The rebase runs on the AST this parse already produced, with the same
	// allocator: no second allocator, no second parse and no full-text copy.
	#[cfg(feature = "RestReactorBuild")]
	if let Some(Rebase) = Rebase {
		crate::Compiler::Lifecycle::Run::Rebase::Program::Fn(
			&Allocator,
			&mut Program,
			Rebase,
		);
	}

	R!(super::Transform::Fn(&Allocator, &mut Program, FilePath, Kind, Transform)
		|> Try_Anyhow("Transform errors: {:?}"))?;

	// `Program` is still borrowed from `Allocator`, which is still alive: that
	// is the whole point of doing the three stages in one scope.
	R!(Generate::Fn::Fn(&Allocator, &Program, Kind, Output, Generator)
		|> Try_Anyhow("Codegen error: {}"))
}

use Syntactic::TypeScript::Oxc::{Allocator, Parser::ParserReturn};

use super::Generate;
use crate::Configuration;
