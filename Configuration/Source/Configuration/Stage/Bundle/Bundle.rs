//! # Configuration::Stage::Bundle::Bundle: a multi-file bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a multi-file bundle.
//!
//! ## Limits
//!
//! - Every other field comes from `Default`.

impl StageBundleRow {

	/// A multi-file bundle.
	pub fn Bundle() -> Self {
		Self { Mode:Mode::BundleModeEnum::Bundle, ..Default::default() }
	}
}

use crate::Bundle::Mode;

use super::StageBundleRow;
