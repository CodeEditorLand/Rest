//! # Configuration::Stage::Worker: the worker options
//!
//! ## Contract
//!
//! - `StageWorker`: the worker options: `Enabled`, `OutputDir`,
//!   `InlineDependencies`, `Kind` and `BootstrapScripts`.
//! - `Struct::default() -> Self`: `Enabled` is `false`, `OutputDir` is
//!   `out/workers`, `InlineDependencies` is `true`, `Kind` is `Module` and
//!   `BootstrapScripts` is empty.
//! - `Struct::Fn() -> Self`: the defaults with `Enabled` set to `true`.
//! - `MUST` read `Enabled`, `Kind` and `OutputDir` from this struct in
//!   `Worker::Detect`: a disabled build yields no workers (mechanism: `match
//!   Config.Enabled`) and a shared worker file name forces `Kind` to `Classic`.
//! - `MUST` keep `OutputDir` the only destination: worker output paths join
//!   `OutputDir` (mechanism: `Path::join`).
//!
//! ## Limits
//!
//! - This file only holds the options; `Worker::Detect` and `Worker::Bootstrap`
//!   decide how `Kind`, `OutputDir` and the bootstrap fields are applied.
//!
//! Because: one struct means a detected worker and the bootstrap that wraps it
//! cannot disagree about the kind or the output directory.

pub mod Fn;

pub mod ImplDefault;

/// The worker options.
#[derive(Debug, Clone)]
pub struct StageWorker {
	/// Enable worker compilation.
	pub Enabled: bool,

	/// The directory worker bundles are written to.
	pub OutputDir: String,

	/// Inline the worker's dependencies.
	pub InlineDependencies: bool,

	/// The kind of worker generated.
	pub Kind: Kind::WorkerKindEnum,

	/// Scripts prepended to the worker bootstrap.
	pub BootstrapScripts: Vec<String>,
}

use crate::Worker::Kind;
