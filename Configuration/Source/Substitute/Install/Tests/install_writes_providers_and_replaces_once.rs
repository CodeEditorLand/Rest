//! # Substitute::Install::Tests::install_writes_providers_and_replaces_once: the pass writes every provider, replaces the upstream modules and is idempotent on a second run

/// The pass writes every provider, replaces the upstream modules and is
/// idempotent on a second run.
#[test]
fn install_writes_providers_and_replaces_once() {
	let Root = std::env::temp_dir()
		.join(format!("rest-substitute-install-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	Write(
		&Root,
		"vs/platform/telemetry/common/telemetryService.js",
		"export class TelemetryService {}\n",
	);

	Write(
		&Root,
		"vs/platform/extensionManagement/common/\
			 extensionGalleryService.js",
		"export class AbstractExtensionGalleryService {}\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/electron-browser/updateService.js",
		"// upstream update service\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"// upstream browser update service\n",
	);

	let First = With_Owner(&Root, false, ServiceOwner::LandHost);

	assert!(First.Refused.is_empty(), "{:?}", First.Refused);

	assert!(!First.Written.is_empty());

	let Telemetry = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/CELTelemetryService.js"),
	)
	.expect("telemetry provider");

	assert!(Telemetry.contains(TelemetryMarker));

	assert!(Telemetry.contains("customEndpointTelemetry:publicLog"));

	let TelemetryOriginal = std::fs::read_to_string(
		Root.join("vs/platform/telemetry/common/telemetryService.js"),
	)
	.expect("telemetry re-export");

	assert!(TelemetryOriginal.contains(TelemetryMarker));

	assert!(TelemetryOriginal.contains("CELTelemetryService.js"));

	assert!(TelemetryOriginal.contains("TelemetryService"));

	assert_eq!(
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
				 CELNativeExtensionGalleryService.js",
		))
		.expect("native gallery copy"),
		"export class AbstractExtensionGalleryService {}\n"
	);

	let Gallery =
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("gallery provider");

	assert!(Gallery.contains(GalleryMarker));

	assert!(Gallery.contains("CELNativeExtensionGalleryService.js"));

	let GalleryService = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/\
			 ExtensionGalleryService/Class/AbstractExtensionGalleryService.js",
	))
	.expect("the gallery service leaf is placed");

	assert!(GalleryService.contains("extensions:search"));

	assert!(GalleryService.contains("CELNativeExtensionGalleryService.js"));

	let GalleryOriginal = std::fs::read_to_string(Root.join(
		"vs/platform/extensionManagement/common/\
				 extensionGalleryService.js",
	))
	.expect("gallery re-export");

	assert!(GalleryOriginal.contains(GalleryMarker));

	assert!(GalleryOriginal.contains("CELGalleryService.js"));

	assert!(
		GalleryOriginal.contains("ExtensionGalleryServiceWithNoStorageService")
	);

	let Update = std::fs::read_to_string(Root.join(
		"vs/workbench/services/update/electron-browser/updateService.js",
	))
	.expect("update provider");

	assert!(Update.contains(UpdateMarker));

	assert!(Update.contains("update:checkForUpdates"));

	assert!(Update.contains("IUpdateService"));

	assert!(Update.contains("registerSingleton"));

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js"),
		)
		.expect("browser update provider"),
		Update
	);

	let Second = With_Owner(&Root, false, ServiceOwner::LandHost);

	assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

	assert!(
		Second.Written.is_empty(),
		"second run is a no-op: {:?}",
		Second.Written
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// The stock server path keeps the upstream update registrations, places no
/// Mountain update provider, and refuses a tree that still carries the Land
/// update marker.
#[test]
fn install_keeps_stock_server_update_service() {
	let Root = std::env::temp_dir()
		.join(format!("rest-substitute-stock-update-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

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
		"// upstream desktop update\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"// upstream browser update\n",
	);

	let Stock = With_Owner(&Root, false, ServiceOwner::StockUpstream);

	assert!(Stock.Refused.is_empty(), "{:?}", Stock.Refused);

	assert!(
		!Root
			.join("vs/workbench/services/update/common/CELUpdateService.js")
			.exists(),
		"the stock server places no Mountain update provider"
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js")
		)
		.expect("browser update"),
		"// upstream browser update\n"
	);

	assert_eq!(
		std::fs::read_to_string(Root.join(
			"vs/workbench/services/update/electron-browser/updateService.js"
		))
		.expect("desktop update"),
		"// upstream desktop update\n"
	);

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"/*! LAND_SUBSTITUTE_UPDATE */\n",
	);

	let Stale = With_Owner(&Root, false, ServiceOwner::StockUpstream);

	assert_eq!(Stale.Refused.len(), 1, "{:?}", Stale.Refused);

	assert!(
		Stale.Refused[0].contains("non-LandHost")
			&& Stale.Refused[0].contains("Clean"),
		"the refusal names the variant rule and the Clean rebuild: {:?}",
		Stale.Refused
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use crate::{
	Flavor::ServiceOwner::ServiceOwner,
	Substitute::{
		Contract,
		Install::{
			Contract::{
				GalleryMarker::Const as GalleryMarker,
				TelemetryMarker::Const as TelemetryMarker,
				UpdateMarker::Const as UpdateMarker,
			},
			Provider::{Gallery::Fn as Gallery, Telemetry::Fn as Telemetry},
			Tests::Write::Fn as Write,
			With_Owner,
		},
		Materialize,
		Type,
	},
};
