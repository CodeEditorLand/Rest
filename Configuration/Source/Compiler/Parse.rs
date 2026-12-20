//! # Compiler::Parse: one source text through parse, transform and generate
//!
//! ## Contract
//!
//! - `Compile(<Inputs>) -> Result<Generate::Struct, anyhow::Error>`: creates an
//!   allocator, parses `Text` with `Classify::SourceType::Fn`, applies
//!   `Config.TypeScript` (false disables TypeScript parsing) and `Config.JSX`
//!   (true accepts JSX in any file) to the source type, transforms the program
//!   in place and generates the output in one scope.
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

use oxc_allocator::Allocator;

use oxc_parser::{Parser, ParserReturn};

use super::Generate;

use crate::Configuration;

/// Parse, transform and generate one source text.
///
/// # Errors
///
/// Returns an error when the parser reports diagnostics, or when the transform
/// or code generator fails.
pub fn Compile(
	Text:&str,

	FilePath:&str,

	Config:&Configuration::Parse::Struct,

	Transform:&Configuration::Transform::Struct,

	Output:&std::path::Path,

	Generator:&Configuration::Generate::Struct,
) -> Result<Generate::Struct, anyhow::Error> {

	let Allocator = Allocator::default();

	let Base = crate::Classify::SourceType::Fn(FilePath);

	let Kind = Base
		.with_typescript(Base.is_typescript() && Config.TypeScript)
		.with_jsx(Base.is_jsx() || Config.JSX);

	let Return:ParserReturn = Parser::new(&Allocator, Text, Kind).parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(anyhow::anyhow!("Parse errors: {:?}", Errors));
		},
	}

	let mut Program = Return.program;

	R!(super::Transform::Fn(&Allocator, &mut Program, FilePath, Kind, Transform)
		|> Try_Anyhow("Transform errors: {:?}"))?;

	// `Program` is still borrowed from `Allocator`, which is still alive: that
	// is the whole point of doing the three stages in one scope.
	R!(Generate::Fn(&Allocator, &Program, Kind, Output, Generator)
		|> Try_Anyhow("Codegen error: {}"))
}
