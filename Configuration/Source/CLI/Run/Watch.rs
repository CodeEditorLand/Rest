//! # CLI::Run::Watch: the `Watch` verb
//!
//! ## Contract
//!
//! - `Struct`: the parsed arguments of one `Watch` run: `Input`, `Output`,
//!   `Target`, `Module`, `SourceMaps` and `UseDefineForClassFields`.
//! - `Fn(&Struct) -> anyhow::Result<()>`: builds
//!   `Configuration::Compile::Struct` with `Run::Options::Fn` and the input
//!   root, then runs `Compiler::Watch::Fn`.
//! - Refuses a missing `--Input` or `--Output` at parse time (mechanism:
//!   required clap arguments).
//! - Refuses an exclusion selection: `Exclude` is always empty because a
//!   watched rebuild rebuilds the changed file, not a selected set (mechanism:
//!   fixed field value).
//!
//! ## Limits
//!
//! - The watched root is the `Input` directory; the verb passes no `Pattern`.

use std::path::PathBuf;

use crate::{Compiler, Configuration};

use super::Options;

/// The arguments of one `Watch` run.
pub struct Struct {

	/// Directory to watch for TypeScript files.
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
}

/// Run `Watch`: rebuild the changed file on every write under the input root.
pub async fn Fn(Watch:&Struct) -> anyhow::Result<()> {

	// The watched root is the input directory: every write under it is a
	// candidate for a rebuild.
	Compiler::Watch::Fn(
		PathBuf::from(&Watch.Input),

		Configuration::Compile::Struct {
			Config:Options::Fn(
				&Watch.Target,

				&Watch.Module,

				Watch.SourceMaps,

				Watch.UseDefineForClassFields,
			),

			// A watched rebuild carries no exclusion flag: it rebuilds
			// the file that changed, not a selected set.
			Entry:vec![vec![Watch.Input.clone()]],

			Exclude:vec![],

			Output:Watch.Output.clone(),

			..Configuration::Compile::Struct::default()
		},
	)
	.await
}
