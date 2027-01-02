//! # Test::Extension::BuiltinExtensionExtractCleansFailedEntries: a failed extraction removes the in-flight temporary, publishes no partial entry, and staging removes its hidden temporary directory

/// A failed extraction removes the in-flight temporary, publishes no partial
/// entry, and staging removes its hidden temporary directory when an archive
/// fails after some entries were already extracted.
#[tokio::test]
pub async fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Traversal = Archive_With(&[
		(
			"extension/package.json",

			br#"{"publisher":"ms-vscode","name":"js-debug","version":"1.151.0"}"#,
		),

		("extension/src/extension.js", b"\"use strict\";\n"),

		("extension/../escaped.txt", b"escaped"),
	]);

	let Destination = Root.join("direct");

	std::fs::create_dir_all(&Destination).expect("extraction destination");

	let Error = LibraryRest::Extension::Builtin::Extract::Fn(
		&Traversal,
		&Destination,
		None,
	)
	.expect_err("an archive entry with a parent segment is refused");

	assert!(
		Error.contains("refusing unsafe VSIX entry"),
		"error names the refusal: {Error}"
	);

	assert!(!Root.join("escaped.txt").exists());

	assert!(!Destination.join("escaped.txt").exists());

	assert!(
		Destination.join("src").join("extension.js").is_file(),
		"entries before the refusal are published atomically"
	);

	Assert_No_Temporary(&Destination);

	let Collision = Archive_With(&[
		(
			"extension/package.json",

			br#"{"publisher":"ms-vscode","name":"js-debug","version":"1.151.0"}"#,
		),

		("extension/node", b"file"),

		("extension/node/child.js", b"child"),
	]);

	let Collision_Destination = Root.join("collision");

	std::fs::create_dir_all(&Collision_Destination)
		.expect("collision destination");

	let Error = LibraryRest::Extension::Builtin::Extract::Fn(
		&Collision,
		&Collision_Destination,
		None,
	)
	.expect_err("a file cannot become a parent directory");

	assert!(Error.contains("node"), "error names the blocked path: {Error}");

	assert!(!Collision_Destination.join("node").join("child.js").exists());

	assert_eq!(
		std::fs::read(Collision_Destination.join("node"))
			.expect("published file"),
		b"file".as_slice()
	);

	Assert_No_Temporary(&Collision_Destination);

	let Blocked = Archive_With(&[
		(
			"extension/package.json",

			br#"{"publisher":"ms-vscode","name":"js-debug","version":"1.151.0"}"#,
		),

		("extension/blocked.txt", b"content"),
	]);

	let Blocked_Destination = Root.join("blocked");

	std::fs::create_dir_all(Blocked_Destination.join("blocked.txt"))
		.expect("blocked target directory");

	let Error = LibraryRest::Extension::Builtin::Extract::Fn(
		&Blocked,
		&Blocked_Destination,
		None,
	)
	.expect_err("a directory cannot be replaced by a file");

	assert!(
		Error.contains("blocked.txt"),
		"error names the blocked target: {Error}"
	);

	assert!(Blocked_Destination.join("blocked.txt").is_dir());

	Assert_No_Temporary(&Blocked_Destination);

	let Cache = Root.join("cache");

	std::fs::create_dir_all(&Cache).expect("cache directory");

	let Pin = LibraryRest::Extension::Builtin::Pin::BuiltinPin {
		Name: "ms-vscode.js-debug".to_string(),

		Version: "1.151.0".to_string(),

		SHA256: Hosted::Digest::Bytes::Fn(&Traversal),

		Metadata: None,
	};

	std::fs::write(Cache.join("ms-vscode.js-debug-1.151.0.vsix"), &Traversal)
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

	let Error = LibraryRest::Extension::Builtin::Fn::Stage_With(&Request)
		.await
		.err()
		.expect("strict staging propagates the extraction failure");

	assert!(
		Error.to_string().contains("refusing unsafe VSIX entry"),
		"staging error names the refused entry: {Error}"
	);

	assert!(!ExtensionsRoot.join("ms-vscode.js-debug").exists());

	let Residue: Vec<_> = std::fs::read_dir(&ExtensionsRoot)
		.expect("extensions root")
		.flatten()
		.collect();

	assert!(
		Residue.is_empty(),
		"failed staging must remove its hidden temporary directory: {Residue:?}"
	);

	Assert_No_Temporary(&Root);
}

fn Archive_With(Entries: &[(&str, &[u8])]) -> Vec<u8> {
	let mut Writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));

	let Options = zip::write::SimpleFileOptions::default();

	for (Name, Content) in Entries {
		Writer.start_file(*Name, Options).expect("start archive entry");

		Writer.write_all(Content).expect("write archive entry");
	}

	Writer.finish().expect("finish archive").into_inner()
}

fn Assert_No_Temporary(Directory: &std::path::Path) {
	for File in Hosted::Walk::Files::Fn(Directory, None) {
		let Name = File
			.file_name()
			.map(|Name| Name.to_string_lossy().into_owned())
			.unwrap_or_default();

		assert!(
			!Hosted::File::Writes::WriteAtomicStream::Is_Temp(&Name),
			"temporary file left behind: {}",
			File.display()
		);
	}
}

use std::io::Write as _;
