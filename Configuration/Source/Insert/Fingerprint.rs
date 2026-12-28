//! # Insert::Fingerprint: a stable fingerprint of one payload

/// A stable fingerprint of one payload, so a marker can name what it marks.
pub(super) fn Fn(Payload:&str) -> String {

	Hosted::Digest::Fnv64::Fn(Payload.as_bytes())
}
