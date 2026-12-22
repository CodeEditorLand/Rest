//! # Rest::Build: bake the crate version and compile runtime sources
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads `Cargo.toml`
//!   through `Compositional::Environment::Package_Boilerplate`, emits
//!   `CARGO_PKG_VERSION` from the manifest's version, declares the
//!   `../../Target/Knowledge.redb` rerun trigger, compiles the runtime and
//!   rewrite-program TypeScript, and emits the directives.
//! - `Compile(&mut Build, &Path, &Path, Option<&str>) -> Result<(), Box<dyn
//!   Error>>`: compiles one TypeScript file to `Out` with `esbuild` targeting
//!   `esnext`, optionally forcing an output format, and watches the source.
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
//! - Refuses an unreadable manifest, a missing `esbuild`, a failed esbuild
//!   exit, or an I/O failure (mechanism: `Result` returned from `main`).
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

/// The esbuild binary to run: the workspace binary when present, else `esbuild`
/// from `PATH` (the same preference as `Esbuild::Path`; the pnpm global shim
/// can be a dangling link).
fn Esbuild() -> std::path::PathBuf {
	let Local = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.join("node_modules/esbuild/bin/esbuild");

	match Local.is_file() {
		true => Local,

		false => std::path::PathBuf::from("esbuild"),
	}
}

/// Compile one typed source into JavaScript, watching the source.
///
/// `esbuild` is required: a source that fails to compile fails the build
/// rather than shipping annotations a runtime would choke on.
fn Compile(
	Directives:&mut Build,

	File:&std::path::Path,

	Out:&std::path::Path,

	Format:Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	use std::process::Command;

	Directives.Watch(&File.display().to_string());

	let mut Command = Command::new(Esbuild());

	Command.arg(File);

	// A program is included verbatim and its re-export shape must survive:
	// forcing ESM makes esbuild lower `export { ... } from` into a separate
	// import and export. Runtime sources still compile as ESM.
	if let Some(Format) = Format {
		Command.arg(format!("--format={Format}"));
	}

	let Status = Command
		.arg("--target=esnext")
		.arg(format!("--outfile={}", Out.display()))
		.status();

	match Status {
		Ok(Status) if Status.success() => Ok(()),

		Ok(Status) => {
			Err(format!(
				"Cannot compile {}: esbuild exited with {}.",
				File.display(),
				Status
			)
			.into())
		},

		Err(Cause) => {
			Err(format!(
				"Cannot compile {}: esbuild is required and could not run \
				 ({}).",
				File.display(),
				Cause
			)
			.into())
		},
	}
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
/// `Source/Strip.rs` under `Strip/`, ...): real code, compiled by esbuild to
/// the JavaScript the crate includes. `Inline/` is compiled by `Runtime` with
/// an explicit format, and `Rewrite/Polyfill/` is bundled by
/// `Server::Polyfill` at tree-build time.
fn Scripts(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source = PathBuf::from("Configuration/Source");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?);

	Walk(Directives, &Source, &Source, &Target)?;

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
