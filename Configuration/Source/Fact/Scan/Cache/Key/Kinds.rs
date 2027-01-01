//! # Fact::Scan::Cache::Key::Kinds: digest of the declared fact kinds
//!
//! ## Contract
//!
//! - `Fn(<Kinds>) -> Option<String>`: delegates to
//!   `Hosted::FactScan::Digest::JSON::Fn` - SHA-256 of the JSON serialization
//!   of the declared fact kinds (the default rows plus any promoted from the
//!   store), or `None` when serialization fails.
//! - A `None` makes the caller run the scan without the contribution cache, so
//!   a kinds table that cannot be fingerprinted never reuses a record.
//!
//! ## Limits
//!
//! - Depends on the order and every field of the kinds slice, which is how the
//!   collectors receive it.

/// The digest of the declared fact kinds, or `None` when they cannot be
/// serialized.
pub fn Fn(Kinds:&[Store::Knowledge::FactKind::Type]) -> Option<String> {

	Hosted::FactScan::Digest::JSON::Fn(Kinds)
}
