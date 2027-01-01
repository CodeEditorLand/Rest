//! # Configuration::Stage::Bundle::Requires: whether a configuration bundles
//!
//! ## Contract
//!
//! - `Requires(&self) -> bool`: whether the mode needs actual bundling;
//!   forwards to `Bundle::Mode::Enum::Requires`.
//!
//! ## Limits
//!
//! - It classifies the mode only.

impl StageBundleRow {

	/// Whether this configuration requires actual bundling.
	pub fn Requires(&self) -> bool { self.Mode.Requires() }
}

use super::StageBundleRow;
