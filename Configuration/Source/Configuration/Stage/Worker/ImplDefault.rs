//! # Configuration::Stage::Worker::ImplDefault: the worker option defaults
//!
//! ## Contract
//!
//! - `Default`: `Enabled` false, `OutputDir` `out/workers`,
//!   `InlineDependencies` true, `Kind` `Module`, `BootstrapScripts` empty.
//!
//! ## Limits
//!
//! - It is the standalone default.

impl Default for StageWorker {
	fn default() -> Self {
		Self {
			BootstrapScripts: Vec::new(),

			Enabled: false,

			InlineDependencies: true,

			Kind: Kind::WorkerKindEnum::Module,

			OutputDir: "out/workers".to_string(),
		}
	}
}

use crate::Worker::Kind;
use super::StageWorker;
