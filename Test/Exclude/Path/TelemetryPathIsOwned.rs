//! # Test::Exclude::Path::TelemetryPathIsOwned: a telemetry module path is owned by the `Telemetry` family

/// A telemetry module path is owned by the `Telemetry` family.
#[test]
pub fn Fn() {
	assert!(
		Exclude::Path::Fn("vs/platform/telemetry/common/telemetry.js")
			.iter()
			.any(|Each| Each.Identity == "Telemetry")
	);
}

use LibraryRest::Exclude;
