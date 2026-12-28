//! # Bundle::Builder::Emit::Build: build the bundle by configured mode
//!
//! ## Contract
//!
//! - `Build(&mut self) -> anyhow::Result<Outcome::Struct>`: creates `OutputDir`
//!   and dispatches on `Config.Mode` (`SingleFile` -> `Single`,
//!   `Bundle`/`Watch` -> `Whole`, `Rolldown` -> `Fallback`).
//! - Refuses a missing `OutputDir` by creating it (mechanism:
//!   `create_dir_all`).
//!
//! ## Limits
//!
//! - `Mode::Watch` runs `Whole` once; this layer drives no watcher loop.

impl Struct {

	/// Build the bundle according to the configured mode.
	pub fn Build(&mut self) -> anyhow::Result<Outcome::Struct> {
		std::fs::create_dir_all(&self.Config.OutputDir)?;

		match self.Config.Mode {
			Mode::Enum::SingleFile => self.Single(),

			Mode::Enum::Bundle => self.Whole(),

			Mode::Enum::Watch => self.Whole(),

			Mode::Enum::Rolldown => self.Fallback(),
		}
	}
}

use crate::Bundle::{Mode, Outcome};

use super::super::Struct;
