//! # Build::Cache::Hash::Tests: standard SHA-256 vectors, including empty, one-block and two-block messages

use super::Digest;

/// Standard SHA-256 vectors, including empty, one-block and two-block messages.
#[test]
fn Known_Vectors() {
	assert_eq!(
		Digest(b""),
		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert_eq!(
		Digest(b"abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(
		Digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
		"248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
	);

	assert_eq!(
		Digest(b"The quick brown fox jumps over the lazy dog"),
		"d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
	);
}

/// The cache key owner stays byte-identical to the shared digest owner for
/// every input length around the SHA-256 block boundaries.
#[test]
fn Delegates_To_Hosted_Digest() {
	for Length in [0usize, 1, 3, 55, 56, 63, 64, 65, 128, 1_000] {
		let Bytes: Vec<u8> =
			(0..Length).map(|Each| (Each % 251) as u8).collect();

		assert_eq!(Digest(&Bytes), Hosted::Digest::Bytes::Fn(&Bytes));
	}
}
