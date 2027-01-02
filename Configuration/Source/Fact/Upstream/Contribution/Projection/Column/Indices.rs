//! # Fact::Upstream::Contribution::Projection::Column::Indices: index-list column
//!
//! ## Contract
//!
//! - `Fn(&str, &[usize]) -> Store::Derived::Column::DerivedColumn`: one
//!   `TextList` value of comma-free decimal indices, one string per index.
//!
//! ## Limits
//!
//! - Renders every index through `Column::List`; keeps the given order.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Name: &str,

	Value: &[usize],
) -> Store::Derived::Column::DerivedColumn {
	super::List::Fn(
		Name,
		&Value.iter().map(|Each| Each.to_string()).collect::<Vec<_>>(),
	)
}
