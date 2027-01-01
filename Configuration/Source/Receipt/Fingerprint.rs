//! # Receipt::Fingerprint: a stable fingerprint of one value

/// A stable fingerprint of one value.
pub fn Fn(Value: &str) -> String { Hosted::Digest::Fnv64::Fn(Value.as_bytes()) }
