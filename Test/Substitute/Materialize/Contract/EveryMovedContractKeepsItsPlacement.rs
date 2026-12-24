use LibraryRest::Substitute;

use crate::Support::Electron::Fn as Electron;
use crate::Support::Shared::Fn as Shared;
use crate::Support::Contract::Fn as Contract;
use crate::Support::Reason::Fn as Reason;
use crate::Support::Write::Fn as Write;

/// Each moved contract materialises with its expected relative specifier.
#[test]
pub fn Fn() {
	let Expected:Vec<(&str, &str)> = vec![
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
			Substitute::Type::Materialization::Enum::Ok {
				Specifier: Actual, ..
			} => {
				assert_eq!(Actual, Specifier, "{}", Identity);
			},

			Substitute::Type::Materialization::Enum::Refused { Reason } => {
				panic!("{} must materialise: {}", Identity, Reason);
			},
		}
	}
}
