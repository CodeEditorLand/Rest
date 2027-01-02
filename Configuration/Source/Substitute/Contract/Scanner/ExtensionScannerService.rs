//! # Substitute::Contract::Scanner::ExtensionScannerService: the electron-browser extension scanner declared for the common Mountain-backed provider

/// The electron-browser extension scanner declared for the common
/// Mountain-backed provider.
///
/// `Rewrite::Pass::Builtin` rewrites the scanner
/// (`vs/workbench/services/extensions/electron-browser/
/// extensionsScannerService.js`) so its system scan reads the shipped
/// `extensions.manifest.json`; Rest ships no `CELExtensionsScannerService.js`,
/// so `Substitute::Install` does not apply this contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: ScannerBindings(),

		Identity: "Rest.ExtensionScannerService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/extensions/electron-browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule: "vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Service: "IExtensionsScannerService",

		Surface: Type::Surface::TypeSurfaceEnum::Export,
	}
}

use crate::Substitute::{
	Contract::Scanner::ScannerBindings::Fn as ScannerBindings,
	Type,
};
