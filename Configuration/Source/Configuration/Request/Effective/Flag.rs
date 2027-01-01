//! # Configuration::Request::Effective::Flag: one boolean option
//!
//! ## Contract
//!
//! - `Fn(&serde_json::Value, &str) -> Option<bool>`: reads one boolean option
//!   from a document.
//!
//! ## Limits
//!
//! - A non-boolean value yields `None`.

/// One boolean option.
pub(super) fn Fn(Options: &serde_json::Value, Key: &str) -> Option<bool> {
	R!(Options |> Key(Key) |> Flagged)
}
