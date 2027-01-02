//! # Substitute::Contract::Scanner::ScannerBindings: the names the scanner provider forwards, shared by both variants

/// The names the scanner provider forwards, shared by both variants.
pub(crate) fn Fn() -> Vec<Type::ExportBinding::TypeExportBinding> {
	vec![
		Type::ExportBinding::TypeExportBinding {
			Original: "ExtensionsScannerService".to_string(),

			Replacement: "ExtensionsScannerService".to_string(),
		},
		Type::ExportBinding::TypeExportBinding {
			Original: "IExtensionsScannerService".to_string(),

			Replacement: "IExtensionsScannerService".to_string(),
		},
	]
}

use crate::Substitute::Type;
