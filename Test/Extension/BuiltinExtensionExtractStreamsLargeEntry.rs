//! # Test::Extension::BuiltinExtensionExtractStreamsLargeEntry: a large VSIX entry is streamed through the atomic writer into the destination with bounded copy buffering, its bytes match, and no sibling temporary remains

/// A large VSIX entry is streamed through the atomic writer into the
/// destination with bounded copy buffering, its bytes match, and no sibling
/// temporary remains.
#[test]
pub fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Destination = Temp.path().join("extracted");

	const LARGE_LENGTH: usize = 16 * 1024 * 1024;

	const CHUNK_LENGTH: usize = 64 * 1024;

	let mut Writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));

	let Options = zip::write::SimpleFileOptions::default();

	Writer
		.start_file("extension/package.json", Options)
		.expect("start package manifest");

	Writer
		.write_all(
			br#"{"publisher":"ms-vscode","name":"js-debug","version":"1.151.0"}"#,
		)
		.expect("write package manifest");

	Writer
		.start_file("extension/assets/large.bin", Options)
		.expect("start large entry");

	let mut Expected = Hosted::Digest::Stream::DigestStream::New();

	let mut Chunk = vec![0u8; CHUNK_LENGTH];

	for Block in 0..(LARGE_LENGTH / CHUNK_LENGTH) {
		for (At, Slot) in Chunk.iter_mut().enumerate() {
			*Slot = ((Block * 31 + At * 17 + (At >> 8) * 29) % 251) as u8;
		}

		Expected.Update(&Chunk);

		Writer.write_all(&Chunk).expect("write large entry chunk");
	}

	let Archive = Writer.finish().expect("finish archive").into_inner();

	let Count = LibraryRest::Extension::Builtin::Extract::Fn(
		&Archive,
		&Destination,
		None,
	)
	.expect("extract archive");

	assert_eq!(Count, 2);

	let Manifest: serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Destination.join("package.json"))
			.expect("package manifest"),
	)
	.expect("package manifest json");

	assert_eq!(Manifest["name"].as_str(), Some("js-debug"));

	let Large = Destination.join("assets").join("large.bin");

	assert_eq!(
		std::fs::metadata(&Large).expect("large entry metadata").len() as usize,
		LARGE_LENGTH
	);

	assert_eq!(
		Hosted::Digest::File::Fn(&Large).expect("large entry digest"),
		Expected.Finish()
	);

	for File in Hosted::Walk::Files::Fn(&Destination, None) {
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
