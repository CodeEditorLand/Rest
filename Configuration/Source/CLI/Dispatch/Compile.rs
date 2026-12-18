//! # CLI::Dispatch::Compile: the `compile` verb
//!
//! ## What this is
//!
//! One build over a selected root: the input, output, exclusion, target,
//! module, source-map, class-field and parallel flags, handed to
//! `Compiler::Run::Fn`.
//!
//! ## Why it exists
//!
//! The verb's options are the same value `watch` reads (`Dispatch::Options`),
//! so a watched rebuild produces what the build it follows would produce. The
//! verb owns only the mapping from the parsed surface to the request.
//!
//! ## What it refuses
//!
//! - A second option constructor: the compiler options come from
//!   `Dispatch::Options::Fn`.
//! - A flag that is not a flag: the separator and the suffix are not taken from
//!   the surface; the default carries both.

use clap::ArgMatches;

use crate::{Compiler, Configuration};
use super::Options;

/// Run `compile`: one build over the selected root.
pub async fn Fn(Compile:&ArgMatches) -> anyhow::Result<()> {
	let Input = Compile
		.get_one::<String>("Input")
		.expect("Cannot get Input.")
		.to_owned();

	let Output = Compile
		.get_one::<String>("Output")
		.expect("Cannot get Output.")
		.to_owned();

	let Parallel = Compile.get_flag("Parallel");

	Compiler::Run::Fn(
		Configuration::Compile::Struct {
			Entry:vec![vec![Input]],

			Exclude:R!(Compile
				.get_one::<String>("Exclude")
				.map(|Each| {
					Each.split(',')
						.map(|One| One.trim().to_string())
						.filter(|One| !One.is_empty())
						.collect()
				})
				|> Default),

			Config:Options::Fn(Compile),

			Output:Output.clone(),

			// The separator and the suffix are not flags: the default
			// carries both, so a caller cannot set them to a value the
			// walker would not match.
			..Configuration::Compile::Struct::default()
		},
		Parallel,
	)
	.await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `server` runs on its tree.
	let Realised = crate::Apply::Defines(std::path::Path::new(&Output));

	for Each in &Realised.Refused {
		println!("refused	{}: {}", Each.Module, Each.Reason);
	}

	println!("folded	{} module(s)", Realised.Written.len());

	Ok(())
}
