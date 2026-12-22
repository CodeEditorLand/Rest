//! # CLI::Run::Provider: print the provider-owned defines for shell entry points
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: prints POSIX shell `export` lines for
//!   `__DEV__`, `__TRACK_DISPOSABLES__`, `__INCREMENT__` and
//!   `__LAND_DEFINES__` (the JSON map of every define table row), all resolved
//!   by `Common::Build::Dev`, `Common::Build::Increment` and
//!   `Common::Build::Define`.
//!
//! ## Limits
//!
//! - Prints shell syntax only; it does not write a file or spawn a build.

use std::collections::HashMap;

/// Single-quote one shell value.
fn Quote(Value:&str) -> String {
	format!("'{}'", Value.replace('\'', "'\\''"))
}

/// Print the provider-owned defines as shell exports.
pub fn Fn() -> anyhow::Result<()> {
	let Env:HashMap<String, String> = std::env::vars().collect();

	let Dev = Common::Build::Dev::Resolve(&Env);

	let Track = Common::Build::Dev::Track(&Env);

	let Increment = Common::Build::Increment::Resolve(&Env);

	let Defines = Common::Build::Define::Json(&Env);

	println!("export __DEV__={Dev}");

	println!("export __TRACK_DISPOSABLES__={Track}");

	println!("export __INCREMENT__={}", Quote(&Increment));

	println!("export __LAND_DEFINES__={}", Quote(&Defines));

	Ok(())
}
