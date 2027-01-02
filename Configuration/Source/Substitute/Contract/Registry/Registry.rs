//! # Substitute::Contract::Registry::Registry: every contract in this module, in the order they are listed

/// Every contract in this module, in the order they are listed.
pub fn Fn() -> Vec<Type::Substitution::TypeSubstitution> {
	vec![
		ElectronIPCMainProcessService(),
		SharedProcessService(),
		TelemetryService(),
		UpdateService(),
		AbstractUpdateService(),
		ExtensionGalleryService(),
		SearchService(),
		BrowserSearchService(),
		ExtensionScannerService(),
		BrowserExtensionScannerService(),
	]
}

use crate::Substitute::{
	Contract::{
		Scanner::{
			BrowserExtensionScannerService::Fn as BrowserExtensionScannerService,
			ExtensionScannerService::Fn as ExtensionScannerService,
		},
		Search::{
			BrowserSearchService::Fn as BrowserSearchService,
			SearchService::Fn as SearchService,
		},
		Service::{
			AbstractUpdateService::Fn as AbstractUpdateService,
			ElectronIPCMainProcessService::Fn as ElectronIPCMainProcessService,
			ExtensionGalleryService::Fn as ExtensionGalleryService,
			SharedProcessService::Fn as SharedProcessService,
			TelemetryService::Fn as TelemetryService,
			UpdateService::Fn as UpdateService,
		},
	},
	Type,
};
