//! # Fact::Upstream::Contribution::Projection::Fold::Text: the string field of one fact row
//!
//! ## Contract
//!
//! - `Fn(&Value, &str) -> String`: returns the string field, or the empty
//!   string when the field is absent or not a string.
//!
//! ## Limits
//!
//! - Reads only a top-level string field; no coercion or guessing.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Value: &Value,
	Key: &str,
) -> String {
	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

use serde_json::Value;
