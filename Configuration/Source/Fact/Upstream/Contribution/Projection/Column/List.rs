//! # Fact::Upstream::Contribution::Projection::Column::List: text-list column
//!
//! ## Contract
//!
//! - `Fn(&str, &[String]) -> Store::Derived::Column::DerivedColumn`: one
//!   `TextList` value.
//!
//! ## Limits
//!
//! - Wraps the given list of strings only; no formatting or validation.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Name: &str,

	Value: &[String],
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::TextList(
			Value.to_vec(),
		),
	}
}
