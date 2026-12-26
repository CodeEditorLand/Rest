//! # Bundle::Manifest::Hash::Bytes: the lowercase SHA-256 hex of bytes
//!
//! ## Contract
//!
//! - `Fn(&[u8]) -> String`: the lowercase SHA-256 hex digest of `Bytes`.
//!
//! ## Limits
//!
//! - Nothing beyond the digest.

/// The lowercase SHA-256 hex digest of `Bytes`.
pub fn Fn(Bytes:&[u8]) -> String {

	let Digest = sha2::Sha256::digest(Bytes);

	use sha2::Digest as _;

	hex::encode(&Digest)
}
