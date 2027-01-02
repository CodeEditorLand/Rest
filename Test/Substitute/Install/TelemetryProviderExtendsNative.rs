//! # Test::Substitute::Install::TelemetryProviderExtendsNative: the telemetry provider subclasses the upstream module copied beside it (`CELNativeTelemetryService.js`), keeps only Land's host overrides, and a second install run leaves it intact

/// The telemetry provider subclasses the upstream module copied beside it
/// (`CELNativeTelemetryService.js`), keeps only Land's host overrides, and a
/// second install run neither rewrites the native copy with the re-export nor
/// loses the upstream module.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-telemetry-native", "tree");

	let Upstream = "export class TelemetryService {}\n// upstream-sentinel\n";

	Write(&Root, "vs/platform/telemetry/common/telemetryService.js", Upstream);

	let First = Substitute::Install::Fn(&Root, false);

	assert!(First.Refused.is_empty(), "{:?}", First.Refused);

	assert_eq!(
		std::fs::read_to_string(
			Root.join(
				"vs/platform/telemetry/common/CELNativeTelemetryService.js"
			),
		)
		.expect("the upstream telemetry module is copied beside the provider"),
		Upstream
	);

	let Provider = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/CELTelemetryService.js"),
	)
	.expect("the telemetry provider is written");

	assert!(
		Provider
			.contains(Substitute::Install::Contract::TelemetryMarker::Const)
	);

	for Needed in [
		"CELNativeTelemetryService.js",
		"extends NativeTelemetryService",
		"super._updateTelemetryLevel",
		"enableTelemetry === false",
		"waitForExperimentProperties: false",
		"customEndpointTelemetry:publicLog",
		"customEndpointTelemetry:publicLogError",
		"createWithLevel",
		"_doLog",
	] {
		assert!(
			Provider.contains(Needed),
			"the telemetry provider carries {Needed}"
		);
	}

	// Upstream owns the public log surface, the property setters and the
	// configuration schema: the provider must not re-declare them.
	for OwnedByUpstream in [
		"registerConfiguration",
		"publicLog(eventName",
		"setExperimentProperty(",
		"setCommonProperty(",
	] {
		assert!(
			!Provider.contains(OwnedByUpstream),
			"the telemetry provider reuses upstream {OwnedByUpstream}"
		);
	}

	let Original = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/telemetryService.js"),
	)
	.expect("the telemetry re-export is written");

	assert!(Original.contains("CELTelemetryService.js"));

	assert!(
		!Original.contains("upstream-sentinel"),
		"the original is replaced by the re-export"
	);

	let Second = Substitute::Install::Fn(&Root, false);

	assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

	assert!(
		Second.Written.is_empty(),
		"the second run is a no-op: {:?}",
		Second.Written
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join(
				"vs/platform/telemetry/common/CELNativeTelemetryService.js"
			),
		)
		.expect("the native copy survives the second run"),
		Upstream
	);

	// A substituted original with its native copy missing is refused instead
	// of silently losing the upstream module.
	std::fs::remove_file(
		Root.join("vs/platform/telemetry/common/CELNativeTelemetryService.js"),
	)
	.expect("remove native copy");

	let Third = Substitute::Install::Fn(&Root, false);

	assert!(
		Third.Refused.iter().any(|Each| Each.contains("native copy")),
		"a missing native copy is refused: {:?}",
		Third.Refused
	);

	Scratch::Clean::Fn(&Root);
}

use LibraryRest::Substitute;
use TestSupport::Scratch;

use crate::Support::Write::Fn as Write;
