//! # Test::Extension::BuiltinExtensionPinsComeFromProductJson: the pinned built-ins are read from the product document's `builtInExtensions`, the URL follows the configured gallery shape, and the mode parser keeps the default safe

/// The pinned built-ins are read from the product document's
/// `builtInExtensions`, the download URL follows the configured gallery
/// shape, and the mode parser keeps the default safe.
#[test]
pub fn Fn() {
	let Product = serde_json::json!({
		"builtInExtensions": [
			{
				"metadata": {
					"id": "25629058-ddac-4e17-abba-74678e126c5d"
				},
				"name": "ms-vscode.js-debug",
				"sha256": "d2192e1dc0475330b306f637e286189981f54ab498655e746a4d81aa3758a4a1",
				"version": "1.151.0"
			},
			{
				"name": "ms-vscode.js-debug-companion",
				"sha256": "7380a890787452f14b2db7835dfa94de538caf358ebc263f9d46dd68ac52de93",
				"version": "1.1.3"
			}
		]
	});

	let Pins = LibraryRest::Extension::Builtin::Pin::Fn(&Product)
		.expect("product pins");

	assert_eq!(Pins.len(), 2);

	assert_eq!(Pins[0].Name, "ms-vscode.js-debug");

	assert_eq!(Pins[0].Version, "1.151.0");

	assert_eq!(
		Pins[0]
			.Metadata
			.as_ref()
			.and_then(|Each| Each.get("id"))
			.and_then(|Each| Each.as_str()),
		Some("25629058-ddac-4e17-abba-74678e126c5d")
	);

	assert!(Pins[1].Metadata.is_none());

	assert_eq!(
		LibraryRest::Extension::Builtin::Gallery::URL::Fn(
			"https://open-vsx.org/api",
			&Pins[0],
		)
		.expect("open vsx url"),
		"https://open-vsx.org/api/ms-vscode/js-debug/1.151.0/file/\
		 ms-vscode.js-debug-1.151.0.vsix"
	);

	assert_eq!(
		LibraryRest::Extension::Builtin::Gallery::URL::Fn(
			"https://marketplace.visualstudio.com/_apis/public/gallery",
			&Pins[0],
		)
		.expect("marketplace url"),
		"https://marketplace.visualstudio.com/_apis/public/gallery/\
		 publishers/ms-vscode/vsextensions/js-debug/1.151.0/vspackage"
	);

	assert_eq!(
		LibraryRest::Extension::Builtin::Cache::File_Name::Fn(&Pins[0]),
		"ms-vscode.js-debug-1.151.0.vsix"
	);

	assert_eq!(
		LibraryRest::Extension::Builtin::Mode::Parse::Fn("offline"),
		LibraryRest::Extension::Builtin::Mode::Enum::BuiltinModeEnum::Cache
	);

	assert_eq!(
		LibraryRest::Extension::Builtin::Mode::Parse::Fn("strict"),
		LibraryRest::Extension::Builtin::Mode::Enum::BuiltinModeEnum::Require
	);

	assert_eq!(
		LibraryRest::Extension::Builtin::Mode::Parse::Fn(""),
		LibraryRest::Extension::Builtin::Mode::Enum::BuiltinModeEnum::Auto
	);

	assert!(
		LibraryRest::Extension::Builtin::Pin::Fn(&serde_json::json!({
			"builtInExtensions": [{"name": "../escape", "version": "1.0.0", "sha256": "d2192e1dc0475330b306f637e286189981f54ab498655e746a4d81aa3758a4a1"}]
		}))
		.is_err(),

		"an unsafe pin name is refused"
	);
}
