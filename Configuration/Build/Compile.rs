//! # Build::Compile: compile one TypeScript source to JavaScript

/// Content-addressed compile cache (on by default; set `LAND_REACTOR_BUILD=0`
/// to disable).
#[path = "Cache.rs"]
pub(super) mod Cache;

/// Compile one TypeScript source to JavaScript with the OXC pipeline, watching
/// the source.
///
/// With the default-on cache the compile is content-addressed through
/// `Cache`: an unchanged source, format and generator with a verified output
/// is skipped, and a missing or altered output is restored from the cached
/// object or recompiled. When `LAND_REACTOR_BUILD` is explicitly disabled the
/// existing compile and write run unchanged.
pub(super) fn Fn(
	Directives:&mut Build,

	File:&std::path::Path,

	Out:&std::path::Path,

	Format:Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch(&File.display().to_string());

	let Source = std::fs::read_to_string(File)?;

	let Cached = Cache::Session::Of(File, Out, Format, Source.as_bytes());

	if let Some(Session) = &Cached {
		match Session.Begin() {
			Cache::Decision::Hit => return Ok(()),

			Cache::Decision::Restore(Bytes) => {
				Session.Restore(&Bytes)?;

				return Ok(());
			},

			Cache::Decision::Compile => {},
		}
	}

	let FilePath = File.display().to_string();

	let Allocator = Allocator::default();

	let Kind = Syntactic::TypeScript::SourceType::Fn::Fn(File)
		.unwrap_or_else(SourceType::unambiguous);

	let Return =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, &Source, Kind);

	if !Return.diagnostics.is_empty() {
		let Messages:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

		return Err(format!(
			"Cannot compile {}: parse errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	let mut Program = Return.program;

	Program.source_type = Kind;

	let Semantic = SemanticBuilder::new().with_enum_eval(true).build(&Program);

	if Semantic.diagnostics.has_errors() {
		let Messages:Vec<String> =
			Semantic.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"Cannot compile {}: semantic errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	let Scoping = Semantic.semantic.into_scoping();

	let mut Environment =
		EnvOptions::from_target("esnext").map_err(|Cause| {
			format!(
				"Cannot compile {}: unknown target esnext: {Cause}",
				FilePath
			)
		})?;

	Environment.module = match Format {
		Some("esm") => OxcModule::Esm,

		Some("cjs") => OxcModule::CommonJS,

		_ => OxcModule::Preserve,
	};

	let mut TypeScript = TypeScriptOptions::default();

	TypeScript.only_remove_type_imports = false;

	let Options = TransformOptions {
		env:Environment,

		typescript:TypeScript,

		..TransformOptions::default()
	};

	let Built = Transformer::new(&Allocator, File, &Options)
		.build_with_scoping(Scoping, &mut Program);

	if Built.diagnostics.has_errors() {
		let Messages:Vec<String> =
			Built.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"Cannot compile {}: transform errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	let Code = Codegen::new()
		.with_options(CodegenOptions {
			// The compiled scripts are program fragments (the `Rewrite/Program`
			// templates and the payload programs), not files a reader opens:
			// their doc comments name the placeholder tokens
			// (`__LAND_ANCHOR__`) that `Rewrite::Program::Render` substitutes,
			// so a comment kept here would be rewritten along with the code.
			// Legal comments (`/*! ... */`) are markers the rewrite passes
			// check for idempotence (`LAND_BUILTIN_EXTENSIONS_MANIFEST`), so
			// they stay.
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
		.code;

	if let Some(Session) = &Cached {
		Session.Finish(Code.as_bytes())?;
	} else {
		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		std::fs::write(Out, Code)?;
	}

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

	Ok(())
}

use Compositional::Build::Build::Struct as Build;
