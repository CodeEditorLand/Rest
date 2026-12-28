//! # Fact::Upstream::TauriConfig::Value: the text of one config value
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: a string as its raw text, a number, bool or null
//!   as its JSON literal, and an array or object as compact JSON text.
//! - Refuses an unserialisable container with an empty string (mechanism:
//!   `unwrap_or_default`).
//!
//! ## Limits
//!
//! - Compact JSON only: whitespace inside a container is not preserved.
//! - Does not distinguish an empty string from a failed serialisation.

/// The scalar text or compact JSON text of one config value.
pub fn Fn(Value:&Value) -> String {

	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Null => "null".to_string(),

		Other => serde_json::to_string(Other).unwrap_or_default(),
	}
}

use serde_json::Value;
