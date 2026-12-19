//! # CLI::Dispatch::Watch: the `watch` verb
//!
//! ## Contract
//!
//! - `Fn(&ArgMatches) -> anyhow::Result<()>`: builds
//!   `Configuration::Compile::Struct` with `Options::Fn` and the input root,
//!   then runs `Compiler::Watch::Fn`.
//! - `MUST` panic with a named message when `Input` or `Output` is missing
//!   (mechanism: `expect`).
//! - Refuses an exclusion selection: `Exclude` is always empty because a
//!   watched rebuild rebuilds the changed file, not a selected set (mechanism:
//!   fixed field value).
//!
//! ## Limits
//!
//! - The watched root is the `Input` directory; the verb passes no `Pattern`.

use std::path::PathBuf;

use clap::ArgMatches;

use crate::{Compiler, Configuration};
use super::Options;

/// Run `watch`: rebuild the changed file on every write under the input root.
///
/// # Panics
///
/// Panics when `Input` or `Output` is absent from the parsed arguments.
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
