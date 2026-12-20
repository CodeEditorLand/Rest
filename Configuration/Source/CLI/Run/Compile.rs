//! # CLI::Dispatch::Compile: the `compile` verb
//!
//! ## Contract
//!
//! - `Fn(&ArgMatches) -> anyhow::Result<()>`: builds
//!   `Configuration::Compile::Struct` from the parsed flags - `Input`,
//!   `Output`, `Parallel`, `Exclude`, and `Options::Fn` - runs
//!   `Compiler::Run::Fn`, then applies the store's fold rules to the output
//!   through `Apply::Defines` and prints the folded and refused counts.
//! - `MUST` panic with a named message when `Input` or `Output` is missing
//!   (mechanism: `expect`).
//! - Refuses a compiler error (mechanism: `anyhow::Result`); fold refusals are
//!   printed, not returned.
//!
//! ## Limits
//!
//! - The separator and suffix of `Entry` are not flags; the default carries
//!   both.
//! - Fold refusals do not change the returned `Ok`.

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
			Config:Options::Fn(Compile),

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
