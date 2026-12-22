//! # Esbuild: the esbuild binary and one compile call
//!
//! ## Contract
//!
//! - `Path(Land:&Path) -> PathBuf`: `<Land>/node_modules/esbuild/bin/esbuild`
//!   when that file exists, else `esbuild` from `PATH` - the workspace binary
//!   is preferred because the pnpm global shim can be a dangling link.
//! - `Build(Land:&Path, Entry:&Path, Out:&Path, Bundle:bool,
//!   Wind:Option<&Path>) -> Result<(), String>`: creates `Out`'s parent, runs
//!   esbuild on `Entry` with `--target=esnext --outfile=<Out>`; with `Bundle`
//!   adds `--bundle` and `--alias:@codeeditorland/wind=<Wind>` (refused when
//!   `Wind` is `None`); refuses a spawn failure or a non-zero exit naming the
//!   entry.
//!
//! ## Limits
//!
//! - Does not watch inputs; the caller decides when to run it.
//! - Does not parse esbuild output; the exit status is the verdict.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

/// The esbuild binary to run for a workspace rooted at `Land`.
pub fn Path(Land:&Path) -> PathBuf {
	let Local = Land.join("node_modules/esbuild/bin/esbuild");

	match Local.is_file() {
		true => Local,

		false => PathBuf::from("esbuild"),
	}
}

/// Compile or bundle one entry with esbuild.
///
/// # Errors
///
/// Returns a message naming `Entry` when esbuild cannot be spawned, exits
/// non-zero, or `Bundle` is set without a `Wind` root.
pub fn Build(
	Land:&Path,

	Entry:&Path,

	Out:&Path,

	Bundle:bool,

	Wind:Option<&Path>,
) -> Result<(), String> {
	if let Some(Parent) = Out.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Each| format!("esbuild out {}: {Each}", Out.display()))?;
	}

	let Binary = Path(Land);

	let mut Command = Command::new(&Binary);

	if Bundle {
		let Wind = Wind.ok_or_else(|| {
			format!("esbuild bundle {}: no Wind root given", Entry.display())
		})?;

		Command.arg("--bundle").arg(format!(
			"--alias:@codeeditorland/wind={}",
			Wind.to_string_lossy()
		));
	}

	let Status = Command
		.arg(Entry)
		.arg("--target=esnext")
		.arg(format!("--outfile={}", Out.display()))
		.status()
		.map_err(|Each| format!("esbuild {}: {Each}", Entry.display()))?;

	match Status.success() {
		true => Ok(()),

		false => {
			Err(format!("esbuild failed for {} ({Status})", Entry.display()))
		},
	}
}
