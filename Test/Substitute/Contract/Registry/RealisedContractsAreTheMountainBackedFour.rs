/// `Realised` is exactly the services Rest ships a real provider for.
#[test]
pub fn Fn() {

	let Realised = Substitute::Contract::Registry::Realised::Fn();

	assert_eq!(Realised.len(), 4);

	assert!(Realised.iter().any(|Each| {
		Each.Identity == "Rest.TelemetryService"
			&& Each.Surface == Substitute::Type::Surface::Enum::Export
	}));

	assert!(Realised.iter().any(|Each| {
		Each.Identity == "Rest.ExtensionGalleryService"
			&& Each.Surface == Substitute::Type::Surface::Enum::Export
	}));

	for Identity in ["Rest.UpdateService", "Rest.AbstractUpdateService"] {
		let Each = Realised
			.iter()
			.find(|Each| Each.Identity == Identity)
			.expect("the update contract is realised");

		assert_eq!(Each.Surface, Substitute::Type::Surface::Enum::Registration);

		assert_eq!(
			Each.ProviderModule,

			"vs/workbench/services/update/common/CELUpdateService.js"
		);
	}

	assert!(matches!(
		Substitute::Materialize::Fn(
			Realised
				.iter()
				.find(|Each| Each.Identity == "Rest.TelemetryService")
				.expect("telemetry")
		),

		Substitute::Type::Materialization::Enum::Ok { .. }
	));

	assert!(matches!(
		Substitute::Materialize::Fn(
			Realised
				.iter()
				.find(|Each| Each.Identity == "Rest.ExtensionGalleryService")
				.expect("gallery")
		),

		Substitute::Type::Materialization::Enum::Ok { .. }
	));
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
