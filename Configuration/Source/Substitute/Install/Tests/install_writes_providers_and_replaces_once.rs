//! # Substitute::Install::Tests::install_writes_providers_and_replaces_once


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

		let First = Fn(&Root, false);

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

		let Native = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
				 CELNativeExtensionGalleryService.js",
		))
		.expect("native gallery copy");

		assert_eq!(Native, "export class AbstractExtensionGalleryService {}\n");

		let Gallery = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("gallery provider");

		assert!(Gallery.contains(GalleryMarker));

		assert!(Gallery.contains("extensions:search"));

		assert!(Gallery.contains("CELNativeExtensionGalleryService.js"));

		let GalleryOriginal = std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/\
				 extensionGalleryService.js",
		))
		.expect("gallery re-export");

		assert!(GalleryOriginal.contains(GalleryMarker));

		assert!(GalleryOriginal.contains("CELGalleryService.js"));

		assert!(
			GalleryOriginal
				.contains("ExtensionGalleryServiceWithNoStorageService")
		);

		let Update = std::fs::read_to_string(Root.join(
			"vs/workbench/services/update/electron-browser/updateService.js",
		))
		.expect("update provider");

		assert!(Update.contains(UpdateMarker));

		assert!(Update.contains("update:checkForUpdates"));

		assert!(Update.contains("IUpdateService"));

		assert!(Update.contains("registerSingleton"));

		let Browser = std::fs::read_to_string(
			Root.join("vs/workbench/services/update/browser/updateService.js"),
		)
		.expect("browser update provider");

		assert_eq!(Browser, Update);

		let Second = Fn(&Root, false);

		assert!(Second.Refused.is_empty(), "{:?}", Second.Refused);

		assert!(
			Second.Written.is_empty(),
			"second run is a no-op: {:?}",
			Second.Written
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
use crate::Substitute::Install::Contract::TelemetryMarker::Const as TelemetryMarker;
use crate::Substitute::Install::Contract::GalleryMarker::Const as GalleryMarker;
use crate::Substitute::Install::Contract::UpdateMarker::Const as UpdateMarker;
use crate::Substitute::Install::Provider::Telemetry::Fn as Telemetry;
use crate::Substitute::Install::Provider::Update::Fn as Update;
use crate::Substitute::Install::Provider::Gallery::Fn as Gallery;
use crate::Substitute::Install::Fn as Fn;
use crate::Substitute::Install::Tests::Write::Fn as Write;
