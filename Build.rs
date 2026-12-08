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
//! Implementation detail: `Manifest` and `Package` are the deserialisation
//! shapes `main` alone reads, so they live here rather than at their own
//! addresses.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() {
	println!("cargo:rerun-if-changed=Cargo.toml");

	println!(
		"cargo:rustc-env=CARGO_PKG_VERSION={}",
		toml::from_str::<Manifest>(
			&std::fs::read_to_string("Cargo.toml").expect("Cannot Cargo.toml.")
		)
		.expect("Cannot toml.")
		.package
		.version
	);

	Helpers();
}

/// Compile the helper sources into `OUT_DIR` as JavaScript.
///
/// The helpers are typed TypeScript in `Source/Helper`, but what the emitter
/// needs is the JavaScript that runs - so the build compiles them and the crate
/// includes the result, not the source. A helper that fails to compile fails
/// the build rather than shipping annotations a runtime would choke on.
fn Helpers() {
	use std::{path::PathBuf, process::Command};

	let Source = PathBuf::from("Source").join("Helper");

	let Target =
		PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set"))
			.join("Helper");

	std::fs::create_dir_all(&Target)
		.expect("Cannot create the helper directory.");

	for Each in ["decorate", "decorateParam", "decorateMetadata", "usingCtx"] {
		let File = Source.join(format!("{}.ts", Each));

		let Out = Target.join(format!("{}.js", Each));

		println!("cargo:rerun-if-changed={}", File.display());

		let Status = Command::new("esbuild")
			.arg(&File)
			.arg("--format=esm")
			.arg("--target=es2020")
			.arg(format!("--outfile={}", Out.display()))
			.status();

		match Status {
			Ok(Status) if Status.success() => {},

			Ok(Status) => {
				panic!(
					"Cannot compile the helper {}: esbuild exited with {}.",
					Each, Status
				)
			},

			Err(Cause) => {
				panic!(
					"Cannot compile the helper {}: esbuild is required and \
					 could not run ({}).",
					Each, Cause
				)
			},
		}
	}
}

use serde::Deserialize;
