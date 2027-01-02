//! # Server::Product::Sequential_Row: one `Sequential` Freeze row as a sequential selection: `Target` is the module and `Key` the entry; `Value` is the selection marker

/// One `Sequential` Freeze row as a sequential selection: `Target` is the
/// module and `Key` the entry; `Value` is the selection marker.
pub(crate) fn Fn(
	Row: &Store::Build::Freeze::Type,
) -> Option<Sequential::Selection::SequentialSelectionRow> {
	Hosted::Boundary::Decode::Fn(
		&Row.Value,
		&Hosted::Boundary::Limit::Default(),
	)
	.ok()?;

	Some(Sequential::Selection::SequentialSelectionRow {
		Entry: Row.Key.clone(),

		Module: Row.Target.clone(),
	})
}

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Substitute,
};
