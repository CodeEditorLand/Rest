//! # CLI::Run::Compile: the `Compile` verb
//!
//! ## Contract
//!
//! - `Struct`: the parsed arguments of one `Compile` run: `Input`, `Output`,
//!   `Target`, `Module`, `SourceMaps`, `UseDefineForClassFields`, `Parallel`
//!   and `Exclude`.
//! - `Fn(&Struct) -> anyhow::Result<()>`: builds
//!   `Configuration::Compile::Struct` from the arguments - `Input`, `Output`,
//!   `Parallel`, `Exclude`, and `Run::Options::Fn` - runs `Compiler::Run::Fn`,
//!   then applies the store's fold rules to the output through `Apply::Defines`
//!   and prints the folded and refused counts.
//! - Refuses a missing `--Input` or `--Output` at parse time (mechanism:
//!   required clap arguments) and a compiler error (mechanism:
//!   `anyhow::Result`); fold refusals are printed, not returned.
//!
//! ## Limits
//!
//! - The separator and suffix of `Entry` are not flags; the default carries
//!   both.
//! - Fold refusals do not change the returned `Ok`.

use crate::{Compiler, Configuration};

use super::Options;

/// The arguments of one `Compile` run.
pub struct Struct {

	/// Input directory containing TypeScript files.
	pub Input:String,

	/// Output directory for compiled JavaScript files.
	pub Output:String,

	/// ECMAScript target.
	pub Target:String,

	/// Module system.
	pub Module:String,

	/// Whether to emit source maps.
	pub SourceMaps:bool,

	/// Whether to use `defineForClassFields`.
	pub UseDefineForClassFields:bool,

	/// Whether to compile in parallel.
	pub Parallel:bool,

	/// Path fragments the compile skips.
	pub Exclude:Vec<String>,
}

/// Run `Compile`: one build over the selected root.
pub async fn Fn(Compile:&Struct) -> anyhow::Result<()> {

	Compiler::Run::Fn(
		Configuration::Compile::Struct {
			Config:Options::Fn(
				&Compile.Target,

				&Compile.Module,

				Compile.SourceMaps,

				Compile.UseDefineForClassFields,
			),

			Entry:vec![vec![Compile.Input.clone()]],

			Exclude:Compile.Exclude.clone(),

			Output:Compile.Output.clone(),

			// The separator and the suffix are not flags: the default
			// carries both, so a caller cannot set them to a value the
			// walker would not match.
			..Configuration::Compile::Struct::default()
		},

		Compile.Parallel,
	)
	.await?;

	// The store's fold rules (`Freeze` rows for the active variant) apply to
	// the emitted JavaScript, the same pass `Server` runs on its tree.
	let Realised = crate::Apply::Defines(std::path::Path::new(&Compile.Output));

	for Each in &Realised.Refused {
		println!("refused\t{}: {}", Each.Module, Each.Reason);
	}

	println!("folded\t{} module(s)", Realised.Written.len());

	Ok(())
}
