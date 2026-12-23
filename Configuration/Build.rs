//! # LibraryRest::Build: bake the crate version and compile runtime sources
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads `Cargo.toml`
//!   through `Compositional::Environment::Package_Boilerplate`, emits
//!   `CARGO_PKG_VERSION` from the manifest's version, declares the
//!   `../../Target/Knowledge.redb` rerun trigger, compiles the runtime and
//!   rewrite-program TypeScript, and emits the directives.
//! - `Compile(&mut Build, &Path, &Path, Option<&str>) -> Result<(), Box<dyn
//!   Error>>`: compiles one TypeScript file to `Out` with the OXC pipeline
//!   (parse, transform, codegen), and watches the source. The extension map and
//!   parse are the shared `Syntactic::TypeScript::SourceType::Fn` /
//!   `Syntactic::TypeScript::Parse::Fn` boundary (`.cts` stays TypeScript
//!   CommonJS so a fragment keeps top-level `return`).
//! - `Runtime(&mut Build) -> Result<(), Box<dyn Error>>`: compiles the four
//!   runtime sources into `OUT_DIR/Inline/Runtime`.
//! - `Scripts(&mut Build) -> Result<(), Box<dyn Error>>`: compiles every
//!   `.ts`/`.cts` under `Configuration/Source` (except `Inline/`, compiled by
//!   `Runtime`, and `Rewrite/Polyfill/`, bundled by `Server::Polyfill`) into
//!   `OUT_DIR/<relative>.js`.
//! - Shell polyfill bundles are not compiled here: `Server::Polyfill` bundles
//!   `Configuration/Source/Rewrite/Polyfill/*.ts` into the tree's
//!   `rewrite/Polyfill/` at tree-build time, so `cargo build -p Rest` does not
//!   depend on `Wind/Target`.
//! - `MUST` write runtime output under `OUT_DIR/Inline/Runtime` so the
//!   `include_str!` paths in `Inline::Runtime` resolve.
//! - Refuses an unreadable manifest, a parse/transform/codegen failure, or an
//!   I/O failure (mechanism: `Result` returned from `main`).
//!
//! ## Limits
//!
//! - The manifest read and version extraction are delegated to
//!   `Compositional::Environment::Package_Boilerplate`; this file adds no
//!   manifest parsing of its own.
//! - It compiles only the runtime and rewrite programs; `extensions/*/src` is
//!   not built here.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Compositional::Build::Build;

/// Bake the crate version and compile the runtime and rewrite-program
/// TypeScript into `OUT_DIR`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Compositional::Environment::Package_Boilerplate(&mut Directives)?;

	Identity::Emit::Fn(&mut Directives, &std::env::current_dir()?)?;

	// A `Fact::*!` expansion reads the store at compile time; without this
	// trigger a re-derived fact would leave a stale expansion cached.
	Directives.Watch("../../Target/Knowledge.redb");

	Runtime(&mut Directives)?;

	Scripts(&mut Directives)?;

	Directives.Emit()?;

	Ok(())
}

/// Compile one TypeScript source to JavaScript with the OXC pipeline, watching
/// the source.
fn Compile(
	Directives:&mut Build,

	File:&std::path::Path,

	Out:&std::path::Path,

	Format:Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	use oxc_allocator::Allocator;
	use oxc_codegen::{Codegen, CodegenOptions, CommentOptions, LegalComment};
	use oxc_semantic::SemanticBuilder;
	use oxc_span::SourceType;
	use oxc_transformer::{
		EnvOptions,
		Module as OxcModule,
		TransformOptions,
		Transformer,
		TypeScriptOptions,
	};

	Directives.Watch(&File.display().to_string());

	let Source = std::fs::read_to_string(File)?;

	let FilePath = File.display().to_string();

	let Allocator = Allocator::default();

	let Kind = Syntactic::TypeScript::SourceType::Fn(File)
		.unwrap_or_else(SourceType::unambiguous);

	let Return =
		Syntactic::TypeScript::Parse::Fn(&Allocator, &Source, Kind);

	if !Return.diagnostics.is_empty() {
		let Messages:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics(&Return);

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

	if let Some(Parent) = Out.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	std::fs::write(Out, Code)?;

	Ok(())
}

/// Compile the runtime sources into `OUT_DIR` as JavaScript.
///
/// The four are typed TypeScript beside `Source/Inline/Runtime.rs`, but what
/// the emitter needs is the JavaScript that runs - so the build compiles them
/// and the crate includes the result, not the source.
///
/// The output lands under the module's own address, `OUT_DIR/Inline/Runtime`,
/// so the `include_str!` paths in `Inline::Runtime` and the paths here are the
/// same string. Moving either half alone leaves the crate including a directory
/// nothing writes.
fn Runtime(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source =
		PathBuf::from("Configuration/Source").join("Inline").join("Runtime");

	let Target =
		PathBuf::from(std::env::var("OUT_DIR")?).join("Inline").join("Runtime");

	std::fs::create_dir_all(&Target)?;

	for Each in ["decorate", "decorateParam", "decorateMetadata", "usingCtx"] {
		let Out = Target.join(format!("{}.js", Each));

		Compile(
			Directives,
			&Source.join(format!("{}.ts", Each)),
			&Out,
			Some("esm"),
		)?;
	}

	Ok(())
}

/// Compile every source script into `OUT_DIR/<relative>.js`.
///
/// A source script is a TypeScript file beside its owning module
/// (`Source/Rewrite/Program.rs` under `Rewrite/Program/`,
/// `Source/Rewrite/Builtin.rs` under `Rewrite/Builtin/`,
/// `Source/Rewrite/Search.rs` under `Rewrite/Search/`,
/// `Source/Strip.rs` under `Strip/`, ...): real code, compiled by OXC to
/// the JavaScript the crate includes. `Inline/` is compiled by `Runtime` with
/// an explicit format, and `Rewrite/Polyfill/` is bundled by
/// `Server::Polyfill` at tree-build time with Rolldown.
fn Scripts(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source = PathBuf::from("Configuration/Source");

	Walk(
		Directives,
		&Source,
		&Source,
		&PathBuf::from(std::env::var("OUT_DIR")?),
	)?;

	Ok(())
}

/// Compile every `.ts`/`.cts` under one directory, descending into
/// subdirectories.
fn Walk(
	Directives:&mut Build,

	Root:&std::path::Path,

	Dir:&std::path::Path,

	Target:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			let Relative = Path.strip_prefix(Root)?;

			if Relative == std::path::Path::new("Inline")
				|| Relative == std::path::Path::new("Rewrite/Polyfill")
			{
				continue;
			}

			Walk(Directives, Root, &Path, Target)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		// `.ts` is a module program; `.cts` is a fragment placed inside a
		// method body, where a top-level `return` is valid in CommonJS but
		// rejected in an ECMAScript module.
		if Extension != Some("ts") && Extension != Some("cts") {
			continue;
		}

		let Out = Target.join(Path.strip_prefix(Root)?).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		Compile(Directives, &Path, &Out, None)?;
	}

	Ok(())
}
