//! # Test::Extension::BuiltinExtensionRejectsUnverifiedArchive: a cache archive that does not match the pin is ignored in soft mode and fails strict mode; an archive entry that escapes the destination is refused

/// A cache archive that does not match the pin is ignored in soft mode and
/// fails strict mode, and an archive entry that escapes the destination is
/// refused before anything is written outside it.
#[tokio::test]
pub async fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Cache = Root.join("cache");

	std::fs::create_dir_all(&Cache).expect("cache directory");

	let Good = Archive_With(&[
		(
			"extension/package.json",

			b"{\"publisher\":\"ms-vscode\",\"name\":\"js-debug\",\"version\":\"1.151.0\"}",
		),

		("extension/src/extension.js", b"\"use strict\";\n"),
	]);

	let Pin = LibraryRest::Extension::Builtin::Pin::BuiltinPin {
		Name: "ms-vscode.js-debug".to_string(),

		Version: "1.151.0".to_string(),

		SHA256: Hosted::Digest::Bytes::Fn(&Good),

		Metadata: None,
	};

	std::fs::write(
		Cache.join("ms-vscode.js-debug-1.151.0.vsix"),
		b"not the pinned archive",
	)
	.expect("corrupt cache archive");

	let ExtensionsRoot = Root.join("extensions");

	let Soft = LibraryRest::Extension::Builtin::Fn::Request {
		ExtensionsRoot: ExtensionsRoot.clone(),

		Pins: vec![Pin.clone()],

		Gallery: None,

		CacheDirectories: vec![Cache.clone()],

		Offline: true,

		Require: false,
	};

	let Outcome = LibraryRest::Extension::Builtin::Fn::Stage_With(&Soft)
		.await
		.expect("soft staging reports the pin missing");

	assert!(Outcome.Staged.is_empty());

	assert_eq!(
		Outcome.Missing,
		vec![String::from("ms-vscode.js-debug@1.151.0")]
	);

	assert!(!ExtensionsRoot.join("ms-vscode.js-debug").exists());

	let Strict = LibraryRest::Extension::Builtin::Fn::Request {
		ExtensionsRoot: ExtensionsRoot.clone(),

		Pins: vec![Pin],

		Gallery: None,

		CacheDirectories: vec![Cache],

		Offline: true,

		Require: true,
	};

	assert!(
		LibraryRest::Extension::Builtin::Fn::Stage_With(&Strict).await.is_err(),
		"strict staging refuses an unverified pin"
	);

	assert!(!ExtensionsRoot.join("ms-vscode.js-debug").exists());

	let Traversal = Archive_With(&[
		(
			"extension/package.json",

			b"{\"publisher\":\"ms-vscode\",\"name\":\"js-debug\",\"version\":\"1.151.0\"}",
		),

		("extension/../escaped.txt", b"escaped"),
	]);

	let Destination = Root.join("extracted");

	std::fs::create_dir_all(&Destination).expect("extraction destination");

	assert!(
		LibraryRest::Extension::Builtin::Extract::Fn(
			&Traversal,
			&Destination,
			None
		)
		.is_err(),
		"an archive entry with a parent segment is refused"
	);

	assert!(!Root.join("escaped.txt").exists());

	assert!(!Destination.join("escaped.txt").exists());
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
