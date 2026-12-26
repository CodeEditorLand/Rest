//! # Bundle::Workbench::Input::Define_Value: one define as replacement text
//!
//! ## Contract
//!
//! - `Fn(&serde_json::Value) -> String`: one define value as Rolldown
//!   replacement text; a string is unquoted, any other value is its JSON text.
//!
//! ## Limits
//!
//! - Nothing beyond the string/JSON distinction.

/// One define value as Rolldown replacement text.
pub(in crate::Bundle::Workbench) fn Fn(Value:&serde_json::Value) -> String {

	match Value {
		serde_json::Value::String(Each) => Each.clone(),

		_ => Value.to_string(),
	}
}
