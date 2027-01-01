//! # Configuration::Stage::Bundle::Watch: a watched bundler request
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a watched build.
//!
//! ## Limits
//!
//! - The current builder runs one build; Rest's `CLI::Run::Build::Watch` owns
//!   the live loop, with `Compiler::Lifecycle::Watch::Poll` as its
//!   dependency-free polling fallback when the native watcher cannot be
//!   created.

impl StageBundleRow {
	/// A watched build.
	pub fn Watch() -> Self {
		Self {
			Mode: Mode::BundleModeEnum::Watch,

			Watch: true,
			..Default::default()
		}
	}
}

use crate::Bundle::Mode;
use super::StageBundleRow;
