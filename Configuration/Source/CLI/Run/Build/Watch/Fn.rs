//! # CLI::Run::Build::Watch::Fn: run `Watch`: single-root watch or live loop
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> anyhow::Result<()>`: with `--Input` and `--Output` (and no
//!   `--Live`) builds `Configuration::Request::Compile::Struct` with
//!   `Run::Options::Fn` and runs `Compiler::Lifecycle::Watch::Fn` over that
//!   root; with `--Live` (or neither root given) runs `Live::Fn` over the whole
//!   Land workspace.
//! - Refuses a half-specified single-root watch (`--Input` without `--Output`
//!   or the reverse) with an error naming the missing flag.
//! - `MUST` select the live mode only when `--Live` is set or both roots are
//!   absent (mechanism: the `match` on `(Input, Output, Live)`).
//!
//! ## Limits
//!
//! - Single-root mode rebuilds the changed file under `Output` with `Exclude`
//!   empty.

/// Run `Watch`: single-root TypeScript watch, or the workspace live loop.
///
/// # Errors
///
/// Returns an error when only one of `--Input`/`--Output` is given, when the
/// single-root watcher fails, or when the live loop cannot start.
pub async fn Fn(Watch:&BuildWatch) -> anyhow::Result<()> {

	let Port = Watch.Port.unwrap_or_else(|| {
		Hosted::Environment::Read::String("LiveReloadPort")
			.and_then(|Each| Each.trim().parse().ok())
			.unwrap_or(35729)
	});

	let Variant = Watch.Variant.clone().or_else(|| {
		Hosted::Environment::Read::String("Variant")
			.map(|Each| Each.trim().to_string())
			.filter(|Each| !Each.is_empty())
	});

	match (Watch.Input.is_some(), Watch.Output.is_some(), Watch.Live) {
		(true, true, false) => {
			let Input = Watch.Input.clone().unwrap_or_default();

			let Output = Watch.Output.clone().unwrap_or_default();

			Compiler::Lifecycle::Watch::Fn(
				PathBuf::from(&Input),

				Configuration::Request::Compile::RequestCompileRow {
					Config:Options::Fn(
						&Watch.Target,

						&Watch.Module,

						Watch.SourceMaps,

						Watch.UseDefineForClassFields,

						Watch.JSX,

						Watch.Minify,

						Watch.Mangle,

						Watch.StripComments,

						Watch.Generated,
					),

					// A watched rebuild carries no exclusion flag: it
					// rebuilds the file that changed, not a selected set.
					Entry:vec![vec![Input]],

					Exclude:vec![],

					Output,

					..Configuration::Request::Compile::RequestCompileRow::default()
				},
			)
			.await
		},

		(true, false, _) => {
			Err(anyhow::anyhow!("Watch: --Output is required with --Input"))
		},

		(false, true, _) => {
			Err(anyhow::anyhow!("Watch: --Input is required with --Output"))
		},

		_ => Live::Fn::Fn(&Live::WatchLive { Port, Variant }).await,
	}
}

use std::path::PathBuf;

use crate::{Compiler, Configuration};

use super::{super::super::Options, Live, BuildWatch};
