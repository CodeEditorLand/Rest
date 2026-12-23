//! # CLI::Run::Watch: the `Watch` verb
//!
//! ## Contract
//!
//! - `Struct`: the parsed arguments of one `Watch` run - the single-root mode
//!   (`Input`, `Output`, `Target`, `Module`, `SourceMaps`,
//!   `UseDefineForClassFields`, `Minify`, `Mangle`, `StripComments`,
//!   `Generated`) and the live workspace mode (`Live`, `Port`, `Variant`).
//! - `Fn(&Struct) -> anyhow::Result<()>`: with `--Input` and `--Output` (and no
//!   `--Live`) builds `Configuration::Compile::Struct` with `Run::Options::Fn`
//!   and runs `Compiler::Watch::Fn` over that root; with `--Live` (or neither
//!   root given) runs `Live::Fn` over the whole Land workspace.
//! - Refuses a half-specified single-root watch (`--Input` without `--Output`
//!   or the reverse) with an error naming the missing flag.
//! - `MUST` select the live mode only when `--Live` is set or both roots are
//!   absent (mechanism: the `match` on `(Input, Output, Live)`).
//!
//! ## Limits
//!
//! - Single-root mode rebuilds the changed file under `Output` with `Exclude`
//!   empty; the live workspace watch is described in `Live.rs`.

pub mod AtlasManifest;

pub mod Inject;

pub mod Live;

pub mod Machine;

pub mod Mount;

pub mod Pipeline;

pub mod Reload;

pub mod Root;

use std::path::PathBuf;

use crate::{Compiler, Configuration};
use super::Options;

/// The arguments of one `Watch` run.
pub struct Struct {
	/// Directory to watch for TypeScript files (single-root mode).
	pub Input:Option<String>,

	/// Output directory for compiled JavaScript files (single-root mode).
	pub Output:Option<String>,

	/// ECMAScript target.
	pub Target:String,

	/// Module system.
	pub Module:String,

	/// Whether to emit source maps.
	pub SourceMaps:bool,

	/// Whether to use `defineForClassFields`.
	pub UseDefineForClassFields:bool,

	/// Whether to minify the generated JavaScript.
	pub Minify:bool,

	/// Whether to rename `#private` class members to short names.
	pub Mangle:bool,

	/// Whether to drop comments from the generated JavaScript.
	pub StripComments:bool,

	/// Whether the emitted modules are generated output: format and stamp
	/// them.
	pub Generated:bool,

	/// Watch the whole workspace and reload the page.
	pub Live:bool,

	/// Live-reload port (`LiveReloadPort` env when unset).
	pub Port:Option<u16>,

	/// Sky shell variant the live loop builds (`Mountain` for the Tauri app).
	pub Variant:Option<String>,
}

/// Run `Watch`: single-root TypeScript watch, or the workspace live loop.
///
/// # Errors
///
/// Returns an error when only one of `--Input`/`--Output` is given, when the
/// single-root watcher fails, or when the live loop cannot start.
pub async fn Fn(Watch:&Struct) -> anyhow::Result<()> {
	let Port = Watch.Port.unwrap_or_else(|| {
		std::env::var("LiveReloadPort")
			.ok()
			.and_then(|Each| Each.trim().parse().ok())
			.unwrap_or(35729)
	});

	let Variant = Watch.Variant.clone().or_else(|| {
		std::env::var("Variant")
			.ok()
			.map(|Each| Each.trim().to_string())
			.filter(|Each| !Each.is_empty())
	});

	match (Watch.Input.is_some(), Watch.Output.is_some(), Watch.Live) {
		(true, true, false) => {
			let Input = Watch.Input.clone().unwrap_or_default();

			let Output = Watch.Output.clone().unwrap_or_default();

			Compiler::Watch::Fn(
				PathBuf::from(&Input),
				Configuration::Compile::Struct {
					Config:Options::Fn(
						&Watch.Target,
						&Watch.Module,
						Watch.SourceMaps,
						Watch.UseDefineForClassFields,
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

					..Configuration::Compile::Struct::default()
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

		_ => Live::Fn(&Live::Struct { Port, Variant }).await,
	}
}
