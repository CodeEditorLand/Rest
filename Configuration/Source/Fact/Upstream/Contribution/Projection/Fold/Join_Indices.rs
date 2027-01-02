//! # Fact::Upstream::Contribution::Projection::Fold::Join_Indices: comma-joined indices
//!
//! ## Contract
//!
//! - `Fn(&[usize]) -> String`: joins the decimal indices with commas.
//!
//! ## Limits
//!
//! - Keeps the given order; no sorting or deduplication.

pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Items: &[usize],
) -> String {
	Items.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}
