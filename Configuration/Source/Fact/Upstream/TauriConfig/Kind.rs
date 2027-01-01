//! # Fact::Upstream::TauriConfig::Kind: the kind name of one config value
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: the kind name of one JSON value: `string`,
//!   `number`, `bool`, `null`, `array` or `object`.
//! - `MUST` answer for every `serde_json::Value` variant (mechanism: exhaustive
//!   `match`).
//!
//! ## Limits
//!
//! - Names only the JSON kind; it does not inspect an array's elements or an
//!   object's keys.

/// The kind name of one config value.
pub fn Fn(Value:&Value) -> String {

	match Value {
		Value::String(_) => "string",

		Value::Number(_) => "number",

		Value::Bool(_) => "bool",

		Value::Null => "null",

		Value::Array(_) => "array",

		Value::Object(_) => "object",
	}
	.to_string()
}

use serde_json::Value;
