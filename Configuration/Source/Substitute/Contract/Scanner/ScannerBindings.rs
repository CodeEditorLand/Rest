//! # Substitute::Contract::Scanner::ScannerBindings

/// The names the scanner provider forwards, shared by both variants.
pub(crate) fn Fn() -> Vec<Type::ExportBinding::Struct> {

	vec![
		Type::ExportBinding::Struct {
			Original:"ExtensionsScannerService".to_string(),

			Replacement:"ExtensionsScannerService".to_string(),
		},

		Type::ExportBinding::Struct {
			Original:"IExtensionsScannerService".to_string(),

			Replacement:"IExtensionsScannerService".to_string(),
		},
	]
}

use crate::Substitute::Type;
