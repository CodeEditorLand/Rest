//! # Configuration::Stage::Bundle::Bundle: a multi-file bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a multi-file bundle.
//!
//! ## Limits
//!
//! - Every other field comes from `Default`.

use crate::Bundle::Mode;

use super::Struct;

impl Struct {
	/// A multi-file bundle.
	pub fn Bundle() -> Self {
		Self { Mode:Mode::Enum::Bundle, ..Default::default() }
	}
}
