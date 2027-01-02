//! # Substitute::Contract::Scanner::BrowserExtensionScannerService: the browser extension scanner declared for the same provider

/// The browser extension scanner declared for the same provider.
///
/// The browser workbench's `ExtensionsScannerService` extends the upstream
/// `AbstractExtensionsScannerService` and is kept unmodified; its system
/// extensions come from the browser builtin scanner
/// (`vs/workbench/services/extensionManagement/browser/
/// builtinExtensionsScannerService.js`), which `Rewrite::Pass::Builtin`
/// rewrites to read the shipped `extensions.manifest.json`. Rest ships no
/// `CELExtensionsScannerService.js`, so `Substitute::Install` does not apply
/// this contract.
pub fn Fn() -> Type::Substitution::TypeSubstitution {
	Type::Substitution::TypeSubstitution {
		Exports: ScannerBindings(),

		Identity: "Rest.BrowserExtensionScannerService".to_string(),

		IncludeDefault: false,

		OriginalModule: "vs/workbench/services/extensions/browser/\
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
