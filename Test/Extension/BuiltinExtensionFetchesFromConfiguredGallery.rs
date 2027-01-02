//! # Test::Extension::BuiltinExtensionFetchesFromConfiguredGallery: a missing cache entry is fetched from a mock marketplace-style gallery, verified against the pin, written to the cache, staged, and then reusable offline from that cache

/// A missing cache entry is fetched from a mock marketplace-style gallery,
/// verified against the pin, written to the cache, staged, and then reusable
/// offline from that cache.
#[tokio::test]
pub async fn Fn() {
	use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Archive = Archive_With(&[
		(
			"extension/package.json",

			b"{\"publisher\":\"ms-vscode\",\"name\":\"js-debug\",\"version\":\"1.151.0\",\"main\":\"./src/extension.js\"}",
		),

		("extension/src/extension.js", b"\"use strict\";\n"),
	]);

	let Pin = LibraryRest::Extension::Builtin::Pin::BuiltinPin {
		Name: "ms-vscode.js-debug".to_string(),

		Version: "1.151.0".to_string(),

		SHA256: Hosted::Digest::Bytes::Fn(&Archive),

		Metadata: None,
	};

	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind mock gallery");

	let Address = Listener.local_addr().expect("mock gallery address");

	let Body = Archive.clone();

	let Server = tokio::spawn(async move {
		let (mut Stream, _) = Listener.accept().await.expect("accept request");

		let mut Buffer = vec![0u8; 8192];

		let Read = Stream.read(&mut Buffer).await.unwrap_or(0);

		let Request = String::from_utf8_lossy(&Buffer[..Read]).to_string();

		assert!(
			Request.starts_with(
				"GET /publishers/ms-vscode/vsextensions/js-debug/1.151.0/\
				 vspackage "
			),
			"unexpected gallery request: {Request}"
		);

		Stream
			.write_all(
				format!(
					"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\n\
			 Content-Length: {}\r\nConnection: close\r\n\r\n",
					Body.len()
				)
				.as_bytes(),
			)
			.await
			.expect("write header");

		Stream.write_all(&Body).await.expect("write body");

		Stream.shutdown().await.expect("close response");
	});

	let Cache = Root.join("cache");

	let ExtensionsRoot = Root.join("extensions");

	let Online = LibraryRest::Extension::Builtin::Fn::Request {
		ExtensionsRoot: ExtensionsRoot.clone(),

		Pins: vec![Pin],

		Gallery: Some(format!("http://{Address}")),

		CacheDirectories: vec![Cache.clone()],

		Offline: false,

		Require: true,
	};

	let Outcome = LibraryRest::Extension::Builtin::Fn::Stage_With(&Online)
		.await
		.expect("fetch and stage from mock gallery");

	Server.await.expect("mock gallery task");

	assert_eq!(
		Outcome.Staged,
		vec![String::from("ms-vscode.js-debug@1.151.0")]
	);

	assert_eq!(
		std::fs::read(Cache.join("ms-vscode.js-debug-1.151.0.vsix"))
			.expect("cached archive"),
		Archive
	);

	assert!(
		ExtensionsRoot
			.join("ms-vscode.js-debug")
			.join("src")
			.join("extension.js")
			.is_file()
	);

	std::fs::remove_dir_all(&ExtensionsRoot).expect("clear staged tree");

	let Offline = LibraryRest::Extension::Builtin::Fn::Request {
		ExtensionsRoot: ExtensionsRoot.clone(),

		Pins: Online.Pins.clone(),

		Gallery: None,

		CacheDirectories: vec![Cache],

		Offline: true,

		Require: true,
	};

	assert_eq!(
		LibraryRest::Extension::Builtin::Fn::Stage_With(&Offline)
			.await
			.expect("stage offline from cache written by the fetch")
			.Staged,
		vec![String::from("ms-vscode.js-debug@1.151.0")]
	);

	assert!(
		ExtensionsRoot
			.join("ms-vscode.js-debug")
			.join("package.json")
			.is_file()
	);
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
