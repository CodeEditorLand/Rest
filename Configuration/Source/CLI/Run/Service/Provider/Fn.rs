//! # CLI::Run::Service::Provider::Fn: print the provider-owned defines
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: prints POSIX shell `export` lines for
//!   `__DEV__`, `__TRACK_DISPOSABLES__`, `__INCREMENT__` and `__LAND_DEFINES__`
//!   (the JSON map of every define table row), all resolved by
//!   `Common::Build::Dev`, `Common::Build::Increment` and
//!   `Common::Build::Define`.
//!
//! ## Limits
//!
//! - Prints shell syntax only; it does not write a file or spawn a build.

use std::collections::HashMap;

use super::Quote;

/// Print the provider-owned defines as shell exports.
pub fn Fn() -> anyhow::Result<()> {
	let Env:HashMap<String, String> = std::env::vars().collect();

	let Dev = Common::Build::Dev::Provider::Resolve::Fn(&Env);

	let Track = Common::Build::Dev::Tracking::Track::Fn(&Env);

	let Increment = Common::Build::Increment::Resolve::Fn(&Env);

	let Defines = Common::Build::Define::Json::Fn(&Env);

	println!("export __DEV__={Dev}");

	println!("export __TRACK_DISPOSABLES__={Track}");

	println!("export __INCREMENT__={}", Quote::Fn(&Increment));

	println!("export __LAND_DEFINES__={}", Quote::Fn(&Defines));

	Ok(())
}
