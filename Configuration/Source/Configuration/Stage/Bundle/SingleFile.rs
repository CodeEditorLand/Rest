//! # Configuration::Stage::Bundle::SingleFile: a single-file bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a single-file build; the current default.
//!
//! ## Limits
//!
//! - Every other field comes from `Default`.

impl StageBundleRow {

	/// A single-file build; the current default.
	pub fn SingleFile() -> Self {
		Self { Mode:Mode::BundleModeEnum::SingleFile, ..Default::default() }
	}
}

use crate::Bundle::Mode;

use super::StageBundleRow;
