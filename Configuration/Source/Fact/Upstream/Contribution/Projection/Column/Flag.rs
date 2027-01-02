//! # Fact::Upstream::Contribution::Projection::Column::Flag: flag column
//!
//! ## Contract
//!
//! - `Fn(&str, bool) -> Store::Derived::Column::DerivedColumn`: one `Flag`
//!   value.
//!
//! ## Limits
//!
//! - Wraps the given bool value only; no formatting or validation.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Name: &str,

	Value: bool,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Flag(Value),
	}
}
