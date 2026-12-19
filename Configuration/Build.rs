//! # Rest::Build: bake the crate version
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and declares the rerun trigger for the manifest.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//!
//! The manifest read is `Connective::Environment::Package_Boilerplate`, shared
//! by every Element build script.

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

use Connective::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Connective::Environment::Package_Boilerplate(&mut Directives)?;

	// A `Fact::*!` expansion reads the store at compile time; without this
	// trigger a re-derived fact would leave a stale expansion cached.
	Directives.Watch("../../Target/Knowledge.redb");

	Runtime(&mut Directives)?;

	Programs(&mut Directives)?;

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
) -> Result<(), Box<dyn std::error::Error>> {
	use std::process::Command;

	Directives.Watch(&File.display().to_string());

	let Status = Command::new("esbuild")
		.arg(File)
		.arg("--format=esm")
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
		let File = Source.join(format!("{}.ts", Each));

		let Out = Target.join(format!("{}.js", Each));

		Compile(Directives, &File, &Out)?;
	}

	Ok(())
}

/// Compile every rewrite program source into `OUT_DIR/Rewrite/Programs`.
///
/// A program is a TypeScript file beside `Source/Rewrite/Programs.rs` (under
/// `Programs/Boot` and `Programs/Checkpoint`): real code, compiled by esbuild
/// to the JavaScript the crate includes. The directory tree is walked, so
/// adding a program needs no change here.
fn Programs(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source =
		PathBuf::from("Configuration/Source").join("Rewrite").join("Programs");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?)
		.join("Rewrite")
		.join("Programs");

	Walk(Directives, &Source, &Source, &Target)?;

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

		if Path.extension().and_then(|Each| Each.to_str()) != Some("ts") {
			continue;
		}

		let Relative = Path.strip_prefix(Root)?;

		let Out = Target.join(Relative).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		Compile(Directives, &Path, &Out)?;
	}

	Ok(())
}
