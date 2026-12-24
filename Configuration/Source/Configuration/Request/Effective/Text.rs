//! # Configuration::Request::Effective::Text: one string option
//!
//! ## Contract
//!
//! - `Fn(&serde_json::Value, &str) -> Option<String>`: reads one string option
//!   from a document.
//!
//! ## Limits
//!
//! - A non-string value yields `None`.

/// One string option.
pub(super) fn Fn(
	Options:&serde_json::Value,

	Key:&str,
) -> Option<String> {
	R!(Options |> Key(Key) |> Texted |> Map(|Each| Each.to_string()))
}
