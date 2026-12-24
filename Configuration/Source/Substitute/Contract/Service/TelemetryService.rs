//! # Substitute::Contract::Service::TelemetryService

use crate::Substitute::Type;


/// `TelemetryService` replaced by the Mountain-forwarding provider.
///
/// `CELTelemetryService.js` keeps the upstream class surface and forwards
/// enabled usage and error events to `customEndpointTelemetry:publicLog` /
/// `customEndpointTelemetry:publicLogError`; it is a no-op only when telemetry
/// is disabled. `Substitute::Install` places the provider and writes the
/// re-export.
pub fn Fn() -> Type::Substitution::Struct {
	Type::Substitution::Struct {
		Exports:vec![Type::ExportBinding::Struct {
			Original:"TelemetryService".to_string(),

			Replacement:"TelemetryService".to_string(),
		}],

		Identity:"Rest.TelemetryService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/platform/telemetry/common/telemetryService.js"
			.to_string(),

		ProviderModule:"vs/platform/telemetry/common/CELTelemetryService.\
		                js"
		.to_string(),

		Service:"telemetryService",

		Surface:Type::Surface::Enum::Export,
	}
}
