//! # Fact::Upstream::Contribution::Projection::Column::Unsigned: unsigned column
//!
//! ## Contract
//!
//! - `Fn(&str, usize) -> Store::Derived::Column::DerivedColumn`: one `Unsigned`
//!   value as `u64`.
//!
//! ## Limits
//!
//! - Wraps the given unsigned count only; no formatting or validation.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Name: &str,

	Value: usize,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	}
}
