//! # CLI::Run::Inspect::History::Short: a short prefix of a hex string
//!
//! ## Contract
//!
//! - `Fn(&str, usize) -> &str`: the first `Count` bytes of a hex string, or the
//!   whole string when shorter.
//!
//! ## Limits
//!
//! - It slices bytes; a multi-byte boundary can yield the whole string.

/// The first `Count` bytes of a hex string, or the whole string when shorter.
pub(super) fn Fn(Text: &str, Count: usize) -> &str {
	Text.get(..Count).unwrap_or(Text)
}
