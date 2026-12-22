//! # Compiler::Generate: a transformed AST to JavaScript text
//!
//! ## Contract
//!
//! - `Struct { Code, Map }`: the generated JavaScript and the optional source
//!   map JSON.
//! - `Fn(<Inputs>) -> Result<Struct, String>`: runs OXC codegen with the
//!   comment and minify options and, when `SourceMap` is set, a source-map path
//!   derived from `SourceMapName` or the output file name, with the path
//!   rendered with `/` separators in the map.
//! - `MUST` emit the generator's own text: no textual class-field rewrite is
//!   applied (mechanism: direct `Codegen::build`).
//! - `MUST` map `Comments` to `CommentOptions::default()` or `disabled()`
//!   explicitly (mechanism: `match Config.Comments`).
//!
//! ## Limits
//!
//! - The only error branch is a refused `SourceMapName`: it must be a plain
//!   file name (no path separator, `..` or NUL), otherwise `Err` is returned.
//! - `_Allocator` is accepted for the pipeline signature and unused.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_codegen::{Codegen, CodegenOptions, CodegenReturn, CommentOptions};
use oxc_span::SourceType;

use crate::Configuration;

/// What one code generation produced: the JavaScript text and the optional
/// source map.
pub struct Struct {
	/// The emitted JavaScript.
	pub Code:String,

	/// The source map, when one was requested.
	pub Map:Option<String>,
}

/// Generate JavaScript from a transformed AST.
///
/// # Errors
///
/// Returns `Err` when `SourceMap` is enabled and `SourceMapName` is not a
/// plain file name (it contains a path separator, `..` or a NUL byte).
pub fn Fn(
	_Allocator:&Allocator,

	Program:&Program<'_>,

	SourceType:SourceType,

	Output:&std::path::Path,

	Config:&Configuration::Generate::Struct,
) -> Result<Struct, String> {
	if Config.SourceMap
		&& !Config.SourceMapName.is_empty()
		&& (Config.SourceMapName.contains('/')
			|| Config.SourceMapName.contains('\\')
			|| Config.SourceMapName.contains("..")
			|| Config.SourceMapName.contains('\0'))
	{
		return Err(format!(
			"SourceMapName '{}' must be a plain file name without path \
			 components",
			Config.SourceMapName
		));
	}

	let Comments = match Config.Comments {
		true => CommentOptions::default(),

		false => CommentOptions::disabled(),
	};

	// The generator only produces a map when it is told where the map will
	// live; the name is part of the map's contents.
	// The generator records this path as the map's `sources[0]`, so it is
	// generated text: render it with `/` separators on every host. The
	// `PathBuf` is only read back by OXC as text, never opened.
	let MapPath = match Config.SourceMap {
		true => {
			let Normalised = Output.to_string_lossy().replace('\\', "/");

			Some(match Config.SourceMapName.is_empty() {
				true => {
					std::path::PathBuf::from(format!("{Normalised}.map"))
				},

				false => {
					let Directory = match Normalised.rsplit_once('/') {
						Some((Each, _)) => format!("{Each}/"),

						None => String::new(),
					};

					std::path::PathBuf::from(format!(
						"{Directory}{}.map",
						Config.SourceMapName
					))
				},
			})
		},

		false => None,
	};

	let Options = CodegenOptions {
		comments:Comments,

		minify:Config.Minify,

		source_map_path:MapPath,
		..Default::default()
	};

	let CodegenReturn { code, map, .. } = Codegen::new()
		.with_options(Options)
		.with_source_type(SourceType)
		.build(Program);

	// Rename `#private` class members in the emitted text: the pass runs on
	// the generated JavaScript, after OXC has finished with the AST.
	let code = match Config.Mangle {
		true => {
			match crate::Mangle::Fn(&code) {
				Ok(Some(Next)) => Next,

				Ok(None) => code,

				Err(Errors) => {
					return Err(format!("Mangle errors: {:?}", Errors));
				},
			}
		},

		false => code,
	};

	Ok(Struct { Code:code, Map:map.map(|Each| Each.to_json_string()) })
}
