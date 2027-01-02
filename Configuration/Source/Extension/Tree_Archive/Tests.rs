//! # Extension::Tree_Archive::Tests: tree archive tag tests: absent or empty trees use `-` and large sources stream equivalently

use super::*;

#[test]
fn Tag_Is_Absent_Or_Empty_Dash_And_Refuses_An_Unreadable_Tree() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Absent = Temp.path().join("absent");

	assert_eq!(Tag(&Absent).expect("absent tree"), "-");

	let Empty = Temp.path().join("empty");

	std::fs::create_dir_all(&Empty).expect("empty directory");

	assert_eq!(Tag(&Empty).expect("empty tree"), "-");

	let File = Temp.path().join("file.rs");

	std::fs::write(&File, "pub fn Source() {}\n").expect("source file");

	assert!(
		Tag(&File).is_err(),
		"a present non-directory tree must refuse the tag"
	);

	let Tree = Temp.path().join("tree");

	std::fs::create_dir_all(Tree.join("Test")).expect("test directory");

	std::fs::write(Tree.join("Main.rs"), "pub fn Main() {}\n")
		.expect("main source");

	std::fs::write(Tree.join("Test/Ignored.rs"), "pub fn Ignored() {}\n")
		.expect("test source");

	let First = Tag(&Tree).expect("tag");

	assert_eq!(First.len(), 64);

	assert_eq!(First, Tag(&Tree).expect("stable tag"));

	std::fs::write(Tree.join("Main.rs"), "pub fn Main() { }\n")
		.expect("changed source");

	assert_ne!(First, Tag(&Tree).expect("changed tag"));
}

#[test]
fn Tag_Streams_Large_Multi_Chunk_Source_Equivalently() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Tree = Temp.path().join("tree");

	std::fs::create_dir_all(&Tree).expect("tree");

	let Bytes: Vec<u8> =
		(0..(3 * 64 * 1024 + 123)).map(|Index| (Index % 251) as u8).collect();

	std::fs::write(Tree.join("Large.rs"), &Bytes).expect("large source");

	// The original material fold: relative path, NUL, SHA-256 hex of the file
	// bytes, newline, hashed with Digest::Bytes.
	let mut Material = Vec::new();

	Material.extend_from_slice(b"Large.rs");

	Material.push(0);

	Material.extend_from_slice(Hosted::Digest::Bytes::Fn(&Bytes).as_bytes());

	Material.push(b'\n');

	let Expected = Hosted::Digest::Bytes::Fn(&Material);

	assert_eq!(Tag(&Tree).expect("tag"), Expected);

	assert_eq!(
		Hosted::Digest::Stream::Read(&Tree.join("Large.rs"))
			.expect("stream read")
			.0,
		Hosted::Digest::Bytes::Fn(&Bytes)
	);
}
