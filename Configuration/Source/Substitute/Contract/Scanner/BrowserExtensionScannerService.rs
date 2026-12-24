//! # Substitute::Contract::Scanner::BrowserExtensionScannerService


/// The browser extension scanner declared for the same provider.
///
/// `Rewrite::Pass::Builtin` does not rewrite the browser scanner variant (the
/// desktop product uses the electron-browser scanner), and Rest ships no
/// `CELExtensionsScannerService.js`, so `Substitute::Install` does not apply
/// it.
pub fn Fn() -> Type::Substitution::Struct {
	Type::Substitution::Struct {
		Exports:ScannerBindings(),

		Identity:"Rest.BrowserExtensionScannerService".to_string(),

		IncludeDefault:false,

		OriginalModule:"vs/workbench/services/extensions/browser/\
		                extensionsScannerService.js"
			.to_string(),

		ProviderModule:"vs/workbench/services/extensions/common/\
		                CELExtensionsScannerService.js"
			.to_string(),

		Service:"IExtensionsScannerService",

		Surface:Type::Surface::Enum::Export,
	}
}

use crate::Substitute::Type;
use crate::Substitute::Contract::Scanner::ScannerBindings::Fn as ScannerBindings;
