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
//! - `Program(&mut Build) -> Result<(), Box<dyn Error>>`: compiles every `.ts`
//!   under `Configuration/Source/Rewrite/Program` into
//!   `OUT_DIR/Rewrite/Program`.
//! - `Polyfill(&mut Build) -> Result<(), Box<dyn Error>>`: bundles the shell
//!   polyfill entries under `Configuration/Source/Rewrite/Polyfill` into
//!   `OUT_DIR/Rewrite/Polyfill` with `esbuild --bundle`, aliasing
//!   `@codeeditorland/wind` to `../Wind`.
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

	let Package = std::env::current_dir()?;

	Identity::Emit::Fn(&mut Directives, &Package)?;

	// A `Fact::*!` expansion reads the store at compile time; without this
	// trigger a re-derived fact would leave a stale expansion cached.
	Directives.Watch("../../Target/Knowledge.redb");

	Runtime(&mut Directives)?;

	Program(&mut Directives)?;

	Polyfill(&mut Directives)?;

	Directives.Emit()?;

	Ok(())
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

	let mut Command = Command::new("esbuild");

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

/// Compile every rewrite program source into `OUT_DIR/Rewrite/Program`.
///
/// A program is a TypeScript file beside `Source/Rewrite/Program.rs` (under
/// `Program/Boot` and `Program/Checkpoint`): real code, compiled by esbuild
/// to the JavaScript the crate includes. The directory tree is walked, so
/// adding a program needs no change here.
fn Program(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source =
		PathBuf::from("Configuration/Source").join("Rewrite").join("Program");

	Walk(
		Directives,
		&Source,
		&Source,
		&PathBuf::from(std::env::var("OUT_DIR")?)
			.join("Rewrite")
			.join("Program"),
	)?;

	Ok(())
}

/// Compile every `.ts` under one directory, descending into subdirectories.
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

/// Bundle the shell polyfill entries into `OUT_DIR/Rewrite/Polyfill`.
///
/// Each entry imports its siblings (`Claim`, `Tauri`, `Telemetry`) and Wind's
/// channel packages, so it is bundled (`--bundle`) with the workspace alias
/// `@codeeditorland/wind` -> `../Wind`; the crate includes the result through
/// `Rewrite::Payload`'s `Polyfill!` macro.
fn Polyfill(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source = PathBuf::from("Configuration/Source")
		.join("Rewrite")
		.join("Polyfill");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?)
		.join("Rewrite")
		.join("Polyfill");

	std::fs::create_dir_all(&Target)?;

	// A change in any sibling or in Wind's channel layer invalidates every
	// bundle, so the directory is the watch unit.
	Directives.Watch(&Source.display().to_string());

	Directives.Watch("../Wind/Target/IPC");

	for Each in ["Telemetry", "FileProtocol", "IPCRenderer", "Process"] {
		Bundle(
			Directives,
			&Source.join(format!("{Each}.ts")),
			&Target.join(format!("{Each}.js")),
		)?;
	}

	Ok(())
}

/// Bundle one TypeScript entry with esbuild, resolving Wind's channel packages.
fn Bundle(
	Directives:&mut Build,

	File:&std::path::Path,

	Out:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	use std::process::Command;

	Directives.Watch(&File.display().to_string());

	let Status = Command::new("esbuild")
		.arg(File)
		.arg("--bundle")
		.arg("--target=esnext")
		.arg("--alias:@codeeditorland/wind=../Wind")
		.arg(format!("--outfile={}", Out.display()))
		.status();

	match Status {
		Ok(Status) if Status.success() => Ok(()),

		Ok(Status) => {
			Err(format!(
				"Cannot bundle {}: esbuild exited with {}.",
				File.display(),
				Status
			)
			.into())
		},

		Err(Cause) => {
			Err(format!(
				"Cannot bundle {}: esbuild is required and could not run \
				 ({}).",
				File.display(),
				Cause
			)
			.into())
		},
	}
}
