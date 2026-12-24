//! # Server::Product::Sequential_Row

use std::path::Path;

use crate::Apply;
use crate::Configure;
use crate::Define;
use crate::Disable;
use crate::Realize;
use crate::Rewrite;
use crate::Sequential;
use crate::Substitute;


/// One `Sequential` Freeze row as a sequential selection: `Target` is the
/// module and `Key` the entry; `Value` is the selection marker.
pub(crate) fn Fn(Row:&Store::Build::Freeze::Type) -> Option<Sequential::Selection::Struct> {
	serde_json::from_str::<serde_json::Value>(&Row.Value).ok()?;

	Some(Sequential::Selection::Struct {
		Entry:Row.Key.clone(),

		Module:Row.Target.clone(),
	})
}
