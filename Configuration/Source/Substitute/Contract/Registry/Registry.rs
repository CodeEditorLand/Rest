//! # Substitute::Contract::Registry::Registry

use crate::Substitute::Type;
use crate::Substitute::Contract::Service::ElectronIPCMainProcessService::Fn as ElectronIPCMainProcessService;
use crate::Substitute::Contract::Service::SharedProcessService::Fn as SharedProcessService;
use crate::Substitute::Contract::Service::TelemetryService::Fn as TelemetryService;
use crate::Substitute::Contract::Service::UpdateService::Fn as UpdateService;
use crate::Substitute::Contract::Service::AbstractUpdateService::Fn as AbstractUpdateService;
use crate::Substitute::Contract::Service::ExtensionGalleryService::Fn as ExtensionGalleryService;
use crate::Substitute::Contract::Search::SearchService::Fn as SearchService;
use crate::Substitute::Contract::Search::BrowserSearchService::Fn as BrowserSearchService;
use crate::Substitute::Contract::Scanner::ExtensionScannerService::Fn as ExtensionScannerService;
use crate::Substitute::Contract::Scanner::BrowserExtensionScannerService::Fn as BrowserExtensionScannerService;


/// Every contract in this module, in the order they are listed.
pub fn Fn() -> Vec<Type::Substitution::Struct> {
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
