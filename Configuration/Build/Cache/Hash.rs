//! # Build::Cache::Hash: SHA-256 over bytes for content-addressed keys

/// SHA-256 digest of `Bytes` as 64 lower-case hex characters.
///
/// Delegates to `Hosted::Digest::Bytes::Fn`: the one SHA-256 byte owner shared
/// by every Element. Rest keeps only this content-addressed cache call site,
/// never a local SHA-256 implementation.
pub(super) fn Digest(Bytes: &[u8]) -> String {
	Hosted::Digest::Bytes::Fn(Bytes)
}

#[cfg(test)]
mod Tests {
	include!("Hash/Tests.rs");
}
