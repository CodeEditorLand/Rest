//! # Substitute::Contract::Service::TelemetryService: `TelemetryService` replaced by the Mountain-forwarding provider

/// `TelemetryService` replaced by the Mountain-forwarding provider.
///
/// `CELTelemetryService.js` extends the upstream `TelemetryService` copied
/// beside it as `CELNativeTelemetryService.js`, keeps the upstream class
/// surface and configuration schema, and overrides only the host seam:
/// enabled usage and error events forward to
/// `customEndpointTelemetry:publicLog` /
/// `customEndpointTelemetry:publicLogError`; it is a no-op only when telemetry
/// is disabled. `Substitute::Install` copies the upstream module beside the
/// provider, places the provider and writes the re-export.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: vec![Type::ExportBinding::TypeExportBinding {
			Original: "TelemetryService".to_string(),

			Replacement: "TelemetryService".to_string(),
		}],

		Identity: "Rest.TelemetryService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/platform/telemetry/common/telemetryService.js"
			.to_string(),

		ProviderModule: "vs/platform/telemetry/common/CELTelemetryService.\
		                js"
		.to_string(),

		Service: "telemetryService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::Type;
