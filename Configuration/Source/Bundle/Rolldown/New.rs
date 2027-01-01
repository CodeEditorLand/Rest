//! # Bundle::Rolldown::New: create the Rolldown bundler wrapper
//!
//! ## Contract
//!
//! - `Fn() -> Self`: a Rolldown bundler wrapper.
//!
//! ## Limits
//!
//! - The wrapper holds no state; `Build` owns every configuration mapping.

impl BundleRolldown {

	/// Create the bundler.
	pub fn Fn() -> Self { Self }
}

use super::BundleRolldown;
