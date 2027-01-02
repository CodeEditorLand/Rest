//! # Test::Constants::ExtensionStorageConstantsAreReflected: the extension storage path constants are reflected

/// The extension storage path constants are reflected.
#[test]
pub fn Fn() {
	let Rows =
		Rows("platform/extensionManagement/common/extensionManagement.ts");

	for (Name, Value) in [
		("DISABLED_EXTENSIONS_STORAGE_PATH", "extensionsIdentifiers/disabled"),
		("ENABLED_EXTENSIONS_STORAGE_PATH", "extensionsIdentifiers/enabled"),
	] {
		let One = Rows
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} is reflected"));

		assert_eq!(One.Value, Value, "{Name} resolves to the exact value");

		assert!(
			One.Origin.contains("extensionManagement.ts#"),
			"{Name} carries its origin: {}",
			One.Origin
		);
	}
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::Constants;

use crate::Support::Rows::Fn as Rows;
