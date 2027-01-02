//! # Test::Substitute::Materialize::Contract::EveryMovedContractKeepsItsPlacement: each moved contract materialises with its expected relative specifier

/// Each moved contract materialises with its expected relative specifier.
#[test]
pub fn Fn() {
	let Expected: Vec<(&str, &str)> = vec![
		("Rest.TelemetryService", "./CELTelemetryService.js"),
		("Rest.ExtensionGalleryService", "./CELGalleryService.js"),
		("Rest.BrowserSearchService", "../common/CELSearchService.js"),
		(
			"Rest.ExtensionScannerService",
			"../common/CELExtensionsScannerService.js",
		),
		(
			"Rest.BrowserExtensionScannerService",
			"../common/CELExtensionsScannerService.js",
		),
	];

	for (Identity, Specifier) in Expected {
		match Substitute::Materialize::Fn(
			&Substitute::Contract::Registry::Registry::Fn()
				.into_iter()
				.find(|Each| Each.Identity == Identity)
				.expect("the contract is in the registry"),
		) {
			Substitute::Type::Materialization::TypeMaterialization::Ok {
				Specifier: Actual,
				..
			} => {
				assert_eq!(Actual, Specifier, "{}", Identity);
			},

			Substitute::Type::Materialization::TypeMaterialization::Refused { Reason } => {
				panic!("{} must materialise: {}", Identity, Reason);
			},
		}
	}
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
