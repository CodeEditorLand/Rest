//! # Compiler::Parse: one source text through parse, transform and generate
//!
//! ## What this is
//!
//! The whole per-file compilation, in one function scope: an allocator is
//! created, the text is parsed into it, the program is transformed in place,
//! and JavaScript is generated from it. Nothing escapes.
//!
//! ## Why it exists
//!
//! The previous shape returned an owned `Parsed::Struct` holding both the
//! allocator and a `Program<'static>` produced by `std::mem::transmute`. It
//! compiled, and it corrupted the AST: `extHostTypes.ts` aborted code
//! generation reading a template literal with 1,038,358,760 quasis, and
//! `actions.ts` aborted printing a property name containing a byte that is not
//! in the source.
//!
//! `Test/Codegen.rs` isolated the cause: OXC alone generates that module
//! cleanly, and so does the transform with the program still borrowed - only
//! the transmuted path corrupts it. So the fix is not a safer transmute, it is
//! not needing one. The AST is created, used and dropped inside this call.
//!
//! ## What it refuses
//!
//! - A parse with errors: the error strings are returned, never a partial AST.
//! - A guessed language: the extension names the `SourceType`, and an unknown
//!   extension is unambiguous JavaScript rather than a guess at TypeScript.
//! - A second parser: every stage below reads the AST this call produced.
//! - A lifetime extension: there is no `unsafe` here, and no value that
//!   outlives the allocator it borrows.
//!
//! Implementation detail: `Determine` maps a file extension to the source
//! type, and is used by `Compile` alone.

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType;

use super::Generate;
use crate::Configuration;

/// Parse, transform and generate one source text.
pub fn Compile(
	Text:&str,

	FilePath:&str,

	_Config:&Configuration::Parse::Struct,

	Transform:&Configuration::Transform::Struct,

	Output:&std::path::Path,

	Generator:&Configuration::Generate::Struct,
) -> Result<Generate::Generated, anyhow::Error> {
	let Allocator = Allocator::default();

	let Kind = Determine(FilePath);

	let Return:ParserReturn = Parser::new(&Allocator, Text, Kind).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(anyhow::anyhow!("Parse errors: {:?}", Errors));
		},
	}

	let mut Program = Return.program;

	super::Transform::Fn(&Allocator, &mut Program, FilePath, Kind, Transform)
		.map_err(|Each| anyhow::anyhow!("Transform errors: {:?}", Each))?;

	// `Program` is still borrowed from `Allocator`, which is still alive: that
	// is the whole point of doing the three stages in one scope.
	Generate::Fn(&Allocator, &Program, Kind, Output, Generator)
		.map_err(|Cause| anyhow::anyhow!("Codegen error: {}", Cause))
}

/// The source type the file's extension names.
fn Determine(FilePath:&str) -> SourceType {
	let Extension = std::path::Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" => SourceType::ts(),

		"tsx" => SourceType::tsx(),

		"mjs" => SourceType::mjs(),

		"cjs" => SourceType::cjs(),

		"js" => SourceType::unambiguous(),

		"jsx" => SourceType::jsx(),

		_ => SourceType::unambiguous(),
	}
}
