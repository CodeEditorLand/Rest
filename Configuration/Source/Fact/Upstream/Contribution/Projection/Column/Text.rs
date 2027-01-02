//! # Fact::Upstream::Contribution::Projection::Column::Text: text column
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Store::Derived::Column::DerivedColumn`: one `Text`
//!   value.
//!
//! ## Limits
//!
//! - Wraps the given panics-free wrapper of one text value only; no formatting
//!   or validation.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}
