//! # Compiler::Generate: a transformed AST to JavaScript text
//!
//! ## What this is
//!
//! The one code generation call: OXC's generator with the minify and
//! comment options, followed by the one rewrite VS Code's class-field form
//! needs.
//!
//! ## Why it exists
//!
//! The generator is the only place that turns an AST back into text, and
//! the class-field rewrite is a post-pass on that text. Keeping them
//! together means the output a caller receives is the output a caller
//! writes, with no second rewriting step to forget.
//!
//! ## What it refuses
//!
//! - A swallowed error: a generator failure is a string, returned.
//! - A silent comment policy: `Comments` maps onto OXC's two extremes
//!   explicitly.
//! - A second codegen: the pipeline generates once per file.
//! - A textual rewrite of class fields: the emitted program is what the
//!   generator produced. `static x = expr` was previously rewritten into
//!   `static { this.x = expr; }` by a regular expression, which cannot see
//!   an initializer containing a semicolon (an arrow body, a template, a
//!   loop) and silently changed evaluation order relative to neighbouring
//!   static fields.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_codegen::{Codegen, CodegenOptions, CodegenReturn, CommentOptions};
use oxc_span::SourceType;

use crate::Configuration;

/// Generate JavaScript from a transformed AST.
pub fn Fn(
	_Allocator:&Allocator,

	Program:&Program<'_>,

	_SourceType:SourceType,

	Config:&Configuration::Generate::Struct,
) -> Result<String, String> {
	let Comments = match Config.Comments {
		true => CommentOptions::default(),

		false => CommentOptions::disabled(),
	};

	let Options = CodegenOptions {
		minify:Config.Minify,

		comments:Comments,
		..Default::default()
	};

	let CodegenReturn { code, .. } =
		Codegen::new().with_options(Options).build(Program);

	Ok(code)
}
