//! # Compiler::Parse: one source text into an OXC AST
//!
//! ## What this is
//!
//! The one parse call: the source type is chosen from the file extension,
//! OXC parses the text, and the result is an owned `Parsed::Struct` holding
//! the program and the allocator it lives in.
//!
//! ## Why it exists
//!
//! One parse per revision is the plan's requirement, and the AST's lifetime
//! is the reason the parse cannot be a free-floating helper: the caller
//! must hold the allocator for as long as it holds the program. Returning
//! both in one value states that in the type.
//!
//! ## What it refuses
//!
//! - A parse with errors: the error strings are returned, never a partial
//!   AST.
//! - A guessed language: the extension names the `SourceType`, and an
//!   unknown extension is unambiguous JavaScript rather than a guess at
//!   TypeScript.
//! - A second parser: every stage below reads the AST this call produced.
//!
//! Implementation detail: `Determine` maps a file extension to the source
//! type, and is used by `Fn` alone.

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType;

use crate::{Compiler::Parsed, Configuration};

/// Parse one source text into an owned AST.
pub fn Fn(
	Text:&str,
	FilePath:&str,
	_Config:&Configuration::Parse::Struct,
) -> Result<Parsed::Struct, Vec<String>> {
	let Allocator = Allocator::default();

	let Kind = Determine(FilePath);

	let Return:ParserReturn = Parser::new(&Allocator, Text, Kind).parse();

	let Errors:Vec<String> =
		Return.errors.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	// SAFETY: `Parsed::Struct` owns both the program and the allocator, and
	// the two are dropped together, so the program never outlives the
	// memory it borrows. The borrow in `Compiler::Struct::Compile` is what
	// keeps the allocator alive for transform and codegen.
	let Program = unsafe {
		std::mem::transmute::<
			oxc_ast::ast::Program<'_>,
			oxc_ast::ast::Program<'static>,
		>(Return.program)
	};

	Ok(Parsed::Struct {
		Program,

		Allocator,

		Errors:vec![],

		Path:FilePath.to_string(),
	})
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
