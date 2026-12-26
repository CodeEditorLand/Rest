//! # Configuration::Stage::Bundle::Watch: a watched bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a watched build.
//!
//! ## Limits
//!
//! - The current builder runs one build; Rest's `CLI::Run::Build::Watch` owns
//!   the live loop.

impl Struct {

	/// A watched build.
	pub fn Watch() -> Self {
		Self { Mode:Mode::Enum::Watch, Watch:true, ..Default::default() }
	}
}

use crate::Bundle::Mode;

use super::Struct;
