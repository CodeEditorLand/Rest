//! # Test::Substitute::Install::InstallWritesProvidersAndReplacesOnce: `Substitute::Install` places the providers, copies the upstream gallery module, writes the re-exports and is idempotent

/// `Substitute::Install` places the providers, copies the upstream gallery
/// module, writes the re-exports and is idempotent.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-substitute-install", "tree");

	Write(
		&Root,
		"vs/platform/telemetry/common/telemetryService.js",
		"export class TelemetryService {}\n",
	);

	Write(
		&Root,
		"vs/platform/extensionManagement/common/extensionGalleryService.js",
		"export class AbstractExtensionGalleryService {}\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/electron-browser/updateService.js",
		"// upstream desktop update service\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"// upstream browser update service\n",
	);

	let First =
		Substitute::Install::With_Owner(&Root, false, ServiceOwner::LandHost);

	assert!(First.Refused.is_empty(), "{:?}", First.Refused);

	assert!(!First.Written.is_empty());

	let Telemetry = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/CELTelemetryService.js"),
	)
	.expect("the telemetry provider is written");

	assert!(
		Telemetry
			.contains(Substitute::Install::Contract::TelemetryMarker::Const)
	);

	assert!(Telemetry.contains("customEndpointTelemetry:publicLog"));

	let TelemetryOriginal = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/telemetryService.js"),
	)
	.expect("the telemetry re-export is written");

	assert!(TelemetryOriginal.contains("CELTelemetryService.js"));

	assert!(TelemetryOriginal.contains("TelemetryService"));

	assert_eq!(
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
			 CELNativeExtensionGalleryService.js",
		))
		.expect("the upstream gallery module is copied"),
		"export class AbstractExtensionGalleryService {}\n"
	);

	let Gallery =
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("the gallery provider is written");

	assert!(
		Gallery.contains(Substitute::Install::Contract::GalleryMarker::Const)
	);

	assert!(Gallery.contains("CELNativeExtensionGalleryService.js"));

	let GalleryService = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/\
			 ExtensionGalleryService/Class/AbstractExtensionGalleryService.js",
	))
	.expect("the gallery service leaf is written");

	assert!(GalleryService.contains("extensions:search"));

	let GalleryOriginal = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/extensionGalleryService.js",
	))
	.expect("the gallery re-export is written");

	assert!(GalleryOriginal.contains("CELGalleryService.js"));

	assert!(
		GalleryOriginal.contains("ExtensionGalleryServiceWithNoStorageService")
	);

	let Update = std::fs::read_to_string(Root.join(
		"vs/workbench/services/update/electron-browser/updateService.js",
	))
	.expect("the desktop update provider is written");

	assert!(
		Update.contains(Substitute::Install::Contract::UpdateMarker::Const)
	);

	for Verb in [
		"update:checkForUpdates",
		"update:downloadUpdate",
		"update:applyUpdate",
		"update:quitAndInstall",
		"update:isLatestVersion",
		"update:_applySpecificUpdate",
		"update:_getInitialState",
	] {
		assert!(Update.contains(Verb), "the update provider wires {Verb}");
	}

	assert!(Update.contains("IUpdateService"));

	assert!(Update.contains("registerSingleton"));

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js")
		)
		.expect("the browser update provider is written"),
		Update
	);

	let Second =
		Substitute::Install::With_Owner(&Root, false, ServiceOwner::LandHost);

	assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

	assert!(
		Second.Written.is_empty(),
		"the second run is a no-op: {:?}",
		Second.Written
	);

	Scratch::Clean::Fn(&Root);
}

use LibraryRest::{Flavor::ServiceOwner::ServiceOwner, Substitute};
use TestSupport::Scratch;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
