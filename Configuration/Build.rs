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
//! The manifest read is `Backplane::Environment::Package_Boilerplate`, shared
//! by every Element build script.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use Backplane::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Backplane::Environment::Package_Boilerplate(&mut Directives)?;

	// A `Facts::*!` expansion reads the store at compile time; without this
	// trigger a re-derived fact would leave a stale expansion cached.
	Directives.Watch("../../Target/Knowledge.redb");

	Runtime(&mut Directives)?;

	Directives.Emit()?;

	Ok(())
}

/// Compile the runtime sources into `OUT_DIR` as JavaScript.
///
/// The four are typed TypeScript beside `Source/Inline/Runtime.rs`, but what
/// the emitter needs is the JavaScript that runs - so the build compiles them
/// and the crate includes the result, not the source. One that fails to compile
/// fails the build rather than shipping annotations a runtime would choke on.
///
/// The output lands under the module's own address, `OUT_DIR/Inline/Runtime`,
/// so the `include_str!` paths in `Inline::Runtime` and the paths here are the
/// same string. Moving either half alone leaves the crate including a directory
/// nothing writes.
fn Runtime(Directives:&mut Build) -> Result<(), Box<dyn std::error::Error>> {
	use std::{path::PathBuf, process::Command};

	let Source =
		PathBuf::from("Configuration/Source").join("Inline").join("Runtime");

	let Target =
		PathBuf::from(std::env::var("OUT_DIR")?).join("Inline").join("Runtime");

	std::fs::create_dir_all(&Target)?;

	for Each in ["decorate", "decorateParam", "decorateMetadata", "usingCtx"] {
		let File = Source.join(format!("{}.ts", Each));

		let Out = Target.join(format!("{}.js", Each));

		Directives.Watch(&File.display().to_string());

		let Status = Command::new("esbuild")
			.arg(&File)
			.arg("--format=esm")
			.arg("--target=esnext")
			.arg(format!("--outfile={}", Out.display()))
			.status();

		match Status {
			Ok(Status) if Status.success() => {},

			Ok(Status) => {
				return Err(format!(
					"Cannot compile the helper {}: esbuild exited with {}.",
					Each, Status
				)
				.into());
			},

			Err(Cause) => {
				return Err(format!(
					"Cannot compile the helper {}: esbuild is required and \
					 could not run ({}).",
					Each, Cause
				)
				.into());
			},
		}
	}

	Ok(())
}
