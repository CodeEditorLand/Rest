//! # Test::TauriConfig::UpstreamTauriConfigIsReflected: reflect Mountain's `tauri.conf.json` and assert its representative rows

/// Reflect Mountain's `tauri.conf.json` and assert its representative rows.
#[test]
pub fn Fn() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Mountain/tauri.conf.json");

	let Rows = TauriConfig::Fn(&Path).expect("the Tauri config is reflected");

	assert!(!Rows.is_empty(), "the config entries are reflected");

	for Each in &Rows {
		assert!(!Each.Origin.is_empty(), "every row carries its origin");

		assert_eq!(
			Each.Origin,
			format!("Element/Mountain/tauri.conf.json#{}", Each.Key),
			"every origin names the Mountain config and the row key"
		);

		assert!(!Each.Key.is_empty(), "every row carries a dotted key");

		assert!(
			matches!(
				Each.Kind.as_str(),
				"string" | "number" | "bool" | "null" | "array" | "object"
			),
			"every row carries a known kind: {}",
			Each.Kind
		);
	}

	let Identifier = Rows
		.iter()
		.find(|Each| Each.Key == "identifier")
		.expect("the identifier row is reflected");

	assert_eq!(Identifier.Value, "fiddee.editor.binary");

	assert_eq!(Identifier.Kind, "string");

	let ProductName = Rows
		.iter()
		.find(|Each| Each.Key == "productName")
		.expect("the productName row is reflected");

	assert_eq!(ProductName.Value, "Mountain");

	assert_eq!(ProductName.Kind, "string");

	assert_eq!(
		Rows.iter()
			.find(|Each| Each.Key == "version")
			.expect("the version row is reflected")
			.Value,
		"0.0.1"
	);

	let Icon = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.icon")
		.expect("the bundle.icon row is reflected");

	assert_eq!(Icon.Kind, "array");

	assert!(!Icon.Value.is_empty(), "the container row carries JSON text");

	let IconItem = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.icon[0]")
		.expect("the first icon entry is reflected");

	assert_eq!(IconItem.Value, "icons/32x32.png");

	assert_eq!(IconItem.Kind, "string");

	assert_eq!(
		Rows.iter()
			.find(|Each| Each.Key == "bundle.externalBin[0]")
			.expect("the first external binary is reflected")
			.Value,
		"Binary/node"
	);

	let Nested = Rows
		.iter()
		.find(|Each| Each.Key == "bundle.macOS.dmg.windowSize.width")
		.expect("a nested scalar row is reflected");

	assert_eq!(Nested.Value, "800");

	assert_eq!(Nested.Kind, "number");
}

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::TauriConfig;
