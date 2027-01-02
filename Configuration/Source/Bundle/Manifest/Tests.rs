//! # Bundle::Manifest::Tests: manifest hashing tests: a large multi-chunk file hashes like the in-memory bytes

use super::Hash::File as Hash_File;

#[test]
fn hash_file_streams_large_multi_chunk_file_equivalently() {
	let Root = std::env::temp_dir()
		.join(format!("land-rest-manifest-hash-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch");

	let Bytes: Vec<u8> =
		(0..(3 * 64 * 1024 + 123)).map(|Index| (Index % 251) as u8).collect();

	let File = Root.join("large.bin");

	std::fs::write(&File, &Bytes).expect("large file");

	let Expected = (Bytes.len() as u64, Hosted::Digest::Bytes::Fn(&Bytes));

	assert_eq!(Hash_File::Fn(&File).expect("hash file"), Expected);

	let (SHA256, Length) =
		Hosted::Digest::Stream::Read(&File).expect("stream read");

	assert_eq!((Length, SHA256), Expected);

	let _ = std::fs::remove_dir_all(&Root);
}
