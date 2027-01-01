//! # Rest::Test::TestBuild::GatingIsDefaultOff: the LandTestMode gate is opt-in
//!
//! ## Contract
//!
//! - Only explicit truthy `LandTestMode` values enable test staging; empty,
//!   falsey and unknown values keep staging off (absence law: no implicit
//!   enable).
//!
//! ## Limits
//!
//! - Runtime gate parser only. Feature gating (`TestStage`,
//!   `required-features`) and package lifecycle hooks are enforced by the
//!   workspace/build owners and are not re-asserted as source-text literals.

#[test]
pub fn Fn() {

	// The runtime gate parser: only explicit truthy values enable staging.
	for On in ["1", "on", "true", "yes", " TRUE "] {
		assert!(
			LibraryRest::Test::Gate::Enabled::Parse(On),

			"`{On}` enables test staging"
		);
	}

	for Off in ["", "0", "off", "false", "no", "enabled"] {
		assert!(
			!LibraryRest::Test::Gate::Enabled::Parse(Off),

			"`{Off}` keeps test staging off"
		);
	}
}
