//! # CLI::Dispatch::Watch: the `watch` verb
//!
//! ## What this is
//!
//! Recompile one changed file whenever it is written: the input directory is
//! the watched root, and the compiler options are the same value `compile`
//! reads.
//!
//! ## Why it exists
//!
//! A watched rebuild must produce what the build it follows would produce, so
//! both verbs build their options through `Dispatch::Options::Fn`. The verb
//! owns only the mapping from the parsed surface to the watch request.
//!
//! ## What it refuses
//!
//! - An exclusion flag: a watched rebuild rebuilds the file that changed, not a
//!   selected set, so the flag is not on this verb's surface.
//! - A second option constructor: `Dispatch::Options::Fn` is the one.

use std::path::PathBuf;

use clap::ArgMatches;

use crate::{Compiler, Configuration};
use super::Options;

/// Run `watch`: rebuild the changed file on every write under the input root.
pub async fn Fn(Watch:&ArgMatches) -> anyhow::Result<()> {
	let Input =
		Watch.get_one::<String>("Input").expect("Cannot get Input.").to_owned();

	let Output = Watch
		.get_one::<String>("Output")
		.expect("Cannot get Output.")
		.to_owned();

	// The watched root is the input directory: every write under it is a
	// candidate for a rebuild.
	Compiler::Watch::Fn(
		PathBuf::from(&Input),
		Configuration::Compile::Struct {
			Config:Options::Fn(Watch),

			// A watched rebuild carries no exclusion flag: it rebuilds
			// the file that changed, not a selected set.
			Entry:vec![vec![Input]],

			Exclude:vec![],

			Output,

			..Configuration::Compile::Struct::default()
		},
	)
	.await
}
