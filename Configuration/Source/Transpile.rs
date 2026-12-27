//! # Transpile: one TypeScript source to JavaScript with OXC
//!
//! ## Contract
//!
//! - `Fn(Source: &str, FilePath: &str, Format: Option<&str>) -> Result<String,
//!   String>`: parses `Source` through `Syntactic::TypeScript::Parse::File::Fn`
//!   (the shared extension-to-`SourceType` mapping and parse boundary), runs
//!   OXC's semantic pass with enum evaluation, transforms TypeScript away, and
//!   generates JavaScript with comments preserved.
//! - `Format` selects the module transform: `Some("esm")` -> ESM, `Some("cjs")`
//!   -> CommonJS, anything else -> preserve the module syntax as written.
//! - Refuses a parse, semantic, transform or codegen error as `Err` naming the
//!   file and the stage (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Single-file only: no module resolution, alias, or bundling (see
//!   `Bundler`).
//! - Uses OXC's `esnext` target; no downlevel target is accepted here.

/// Transpile one TypeScript source into JavaScript.
pub fn Fn(
	Source:&str,

	FilePath:&str,

	Format:Option<&str>,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Kind = Syntactic::TypeScript::SourceType::Fn::Fn(Path::new(FilePath))
		.unwrap_or_else(SourceType::unambiguous);

	let Return = Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Kind);

	if !Return.diagnostics.is_empty() {
		let Messages:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

		return Err(format!(
			"Cannot compile {FilePath}: parse errors: {}",
			Messages.join("; ")
		));
	}

	let mut Program = Return.program;

	Program.source_type = Kind;

	let Semantic = SemanticBuilder::new().with_enum_eval(true).build(&Program);

	if Semantic.diagnostics.has_errors() {
		let Messages:Vec<String> = R!(Texted_List(Semantic.diagnostics));

		return Err(format!(
			"Cannot compile {FilePath}: semantic errors: {}",
			Messages.join("; ")
		));
	}

	let Scoping = Semantic.semantic.into_scoping();

	let mut Environment = EnvOptions::from_target("esnext")
		.map_err(|Cause| format!("Cannot compile {FilePath}: {Cause}"))?;

	Environment.module = match Format {
		Some("esm") | Some("esmodule") => OxcModule::Esm,

		Some("cjs") | Some("commonjs") => OxcModule::CommonJS,

		_ => OxcModule::Preserve,
	};

	let mut TypeScript = TypeScriptOptions::default();

	TypeScript.only_remove_type_imports = false;

	let Options = TransformOptions {
		env:Environment,

		typescript:TypeScript,

		..TransformOptions::default()
	};

	let Built = Transformer::new(&Allocator, Path::new(FilePath), &Options)
		.build_with_scoping(Scoping, &mut Program);

	if Built.diagnostics.has_errors() {
		let Messages:Vec<String> = R!(Texted_List(Built.diagnostics));

		return Err(format!(
			"Cannot compile {FilePath}: transform errors: {}",
			Messages.join("; ")
		));
	}

	Ok(Codegen::new()
		.with_options(CodegenOptions {
			comments:CommentOptions {
				normal:false,

				jsdoc:false,

				annotation:true,

				legal:LegalComment::Inline,
			},

			..CodegenOptions::default()
		})
		.with_source_type(Kind)
		.build(&Program)
		.code)
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, CodegenOptions, CommentOptions, LegalComment};
use Syntactic::TypeScript::Oxc::Semantic::SemanticBuilder;
use Syntactic::TypeScript::Oxc::SourceType;
use Syntactic::TypeScript::Oxc::Transformer::{
	EnvOptions,
	Module as OxcModule,
	TransformOptions,
	Transformer,
	TypeScriptOptions,
};
