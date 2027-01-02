//! # Substitute::Materialize::Segments: split a module identity into path segments

/// Split a module identity into path segments.
pub(crate) fn Fn(Module: &str) -> Vec<String> {
	Spatial::Path::Slash::Fn(Module)
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.map(|Each| Each.to_string())
		.collect()
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
