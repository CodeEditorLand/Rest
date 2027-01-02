//! # Test::Extension::BuiltinExtensionStagesFromVerifiedCache: a pin whose cached VSIX matches the product SHA-256 is extracted into the staged extensions root with `__metadata` and recorded as a built-in

/// A pin whose cached VSIX matches the product SHA-256 is extracted into the
/// staged extensions root with `__metadata`, and the existing manifest scan
/// records it as a built-in at its relative path.
#[tokio::test]
pub async fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Cache = Root.join("cache");

	std::fs::create_dir_all(&Cache).expect("cache directory");

	let Archive = Archive_With(&[
		("extension/package.json", r#"{"publisher":"ms-vscode","name":"js-debug","version":"1.151.0","main":"./src/extension.js"}"#.as_bytes()),

		("extension/src/extension.js", b"\"use strict\";\n"),

		("extension.vsixmanifest", b"<vsix/>"),

		("[Content_Types].xml", b"<Types/>"),
	]);

	let Pin = LibraryRest::Extension::Builtin::Pin::BuiltinPin {
		Name: "ms-vscode.js-debug".to_string(),

		Version: "1.151.0".to_string(),

		SHA256: Hosted::Digest::Bytes::Fn(&Archive),

		Metadata: Some(serde_json::json!({
			"id": "25629058-ddac-4e17-abba-74678e126c5d"
		})),
	};

	std::fs::write(Cache.join("ms-vscode.js-debug-1.151.0.vsix"), &Archive)
		.expect("cache archive");

	let ExtensionsRoot = Root.join("extensions");

	let Request = LibraryRest::Extension::Builtin::Fn::Request {
		ExtensionsRoot: ExtensionsRoot.clone(),

		Pins: vec![Pin],

		Gallery: None,

		CacheDirectories: vec![Cache],

		Offline: true,

		Require: true,
	};

	let Outcome = LibraryRest::Extension::Builtin::Fn::Stage_With(&Request)
		.await
		.expect("stage from cache");

	assert_eq!(
		Outcome.Staged,
		vec![String::from("ms-vscode.js-debug@1.151.0")]
	);

	assert!(Outcome.Missing.is_empty());

	let Staged = ExtensionsRoot.join("ms-vscode.js-debug");

	let Manifest: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Staged.join("package.json"))
			.expect("staged package.json"),
	)
	.expect("staged package json");

	assert_eq!(Manifest["publisher"].as_str(), Some("ms-vscode"));

	assert_eq!(
		Manifest["__metadata"]["id"].as_str(),
		Some("25629058-ddac-4e17-abba-74678e126c5d")
	);

	assert!(Staged.join("src").join("extension.js").is_file());

	assert!(!Staged.join("extension.vsixmanifest").exists());

	assert!(!Staged.join("[Content_Types].xml").exists());

	let Hidden: Vec<_> = std::fs::read_dir(&ExtensionsRoot)
		.expect("extensions root")
		.flatten()
		.filter(|Each| Each.file_name().to_string_lossy().starts_with('.'))
		.collect();

	assert!(
		Hidden.is_empty(),
		"staging must not leave hidden temporary directories behind"
	);

	LibraryRest::Extension::Manifest::Fn::Fn(
		&LibraryRest::Layout::RestLayoutRow {
			Dependency: "",

			Extension: "extensions",

			Out: "out",

			Source: "",

			Target: {
				let Eliminated: &'static str = Box::leak(
					Root.to_string_lossy().into_owned().into_boxed_str(),
				);

				Eliminated
			},
		},
	)
	.expect("write extension manifest");

	let Generated: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Root.join("extensions.manifest.json"))
			.expect("generated manifest"),
	)
	.expect("manifest json");

	let Row = Generated["extensions"]
		.as_array()
		.expect("manifest rows")
		.iter()
		.find(|Each| Each["id"].as_str() == Some("ms-vscode.js-debug"))
		.expect("staged built-in row");

	assert_eq!(Row["builtin"].as_bool(), Some(true));

	assert_eq!(Row["path"].as_str(), Some("extensions/ms-vscode.js-debug"));

	assert!(
		Row.get("manifest").is_none(),
		"the manifest boundary carries normalized rows, not raw package.json"
	);

	assert_eq!(
		Row["normalized"]["schema"].as_str(),
		Some(Hosted::ExtensionManifest::Schema::Const)
	);

	assert_eq!(
		Row["normalized"]["identifier"]["value"].as_str(),
		Some("ms-vscode.js-debug")
	);

	for Each in Generated["extensions"].as_array().expect("manifest rows") {
		assert!(
			Each.get("manifest").is_none(),
			"every manifest boundary row is normalized-only"
		);

		assert_eq!(
			Each["normalized"]["schema"].as_str(),
			Some(Hosted::ExtensionManifest::Schema::Const)
		);
	}
}

fn Archive_With(Entries: &[(&str, &[u8])]) -> Vec<u8> {
	use std::io::Write as _;

	let mut Writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));

	let Options = zip::write::SimpleFileOptions::default();

	for (Name, Content) in Entries {
		Writer.start_file(*Name, Options).expect("start archive entry");

		Writer.write_all(Content).expect("write archive entry");
	}

	Writer.finish().expect("finish archive").into_inner()
}
