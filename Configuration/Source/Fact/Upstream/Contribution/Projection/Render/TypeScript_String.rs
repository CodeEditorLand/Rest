//! # Fact::Upstream::Contribution::Projection::Render::TypeScript_String: one typed TypeScript string value
//!
//! ## Contract
//!
//! - `Fn(&str) -> TypeScript_Value`: wraps one text value as a TypeScript
//!   string literal value.
//!
//! ## Limits
//!
//! - Wraps only; escaping is owned by the TypeScript emit owner.

/// Convert one typed text value into one TypeScript string value.
pub(super) fn Fn(Value: &str) -> TypeScript_Value {
	TypeScript_Value::String(Value.to_string())
}

use Syntactic::TypeScript::Model::Value::ModelValueEnum as TypeScript_Value;
