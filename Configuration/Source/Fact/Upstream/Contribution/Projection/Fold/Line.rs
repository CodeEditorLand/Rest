//! # Fact::Upstream::Contribution::Projection::Fold::Line: the line field of one fact row
//!
//! ## Contract
//!
//! - `Fn(&Value) -> u64`: returns the unsigned line field, or zero when absent
//!   or not an unsigned integer.
//!
//! ## Limits
//!
//! - Reads only a top-level unsigned field; no coercion or guessing.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Value: &Value,
) -> u64 {
	Value.get("Line").and_then(Value::as_u64).unwrap_or(0)
}

use serde_json::Value;
