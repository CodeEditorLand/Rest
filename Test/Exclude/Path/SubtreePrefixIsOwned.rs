/// A path deeper in the telemetry subtree is owned by `Telemetry`.
#[test]
pub fn Fn() {

	assert!(
		Exclude::Path::Fn("vs/platform/telemetry/browser/deep/module.js")
			.iter()
			.any(|Each| Each.Identity == "Telemetry")
	);
}

use LibraryRest::Exclude;
