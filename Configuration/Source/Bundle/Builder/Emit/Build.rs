//! # Bundle::Builder::Emit::Build: build the bundle by configured mode
//!
//! ## Contract
//!
//! - `Build(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow>`: creates `OutputDir`
//!   and dispatches on `Config.Mode` (`SingleFile` -> `Single`,
//!   `Bundle`/`Watch` -> `Whole`, `Rolldown` -> `Fallback`).
//! - Refuses a missing `OutputDir` by creating it (mechanism:
//!   `create_dir_all`).
//!
//! ## Limits
//!
//! - `Mode::Watch` runs `Whole` once; this layer drives no watcher loop.

impl BundleBuilder {

	/// Build the bundle according to the configured mode.
	pub fn Build(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow> {
		std::fs::create_dir_all(&self.Config.OutputDir)?;

		match self.Config.Mode {
			Mode::BundleModeEnum::SingleFile => self.Single(),

			Mode::BundleModeEnum::Bundle => self.Whole(),

			Mode::BundleModeEnum::Watch => self.Whole(),

			Mode::BundleModeEnum::Rolldown => self.Fallback(),
		}
	}
}

use crate::Bundle::{Mode, Outcome};

use super::super::BundleBuilder;
