//! # Configuration::Stage::Bundle::Rolldown: a Rolldown bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a Rolldown build, selected explicitly.
//!
//! ## Limits
//!
//! - Every other field comes from `Default`.

impl Struct {

	/// A Rolldown build, selected explicitly.
	pub fn Rolldown() -> Self {
		Self { Mode:Mode::Enum::Rolldown, ..Default::default() }
	}
}

use crate::Bundle::Mode;

use super::Struct;
