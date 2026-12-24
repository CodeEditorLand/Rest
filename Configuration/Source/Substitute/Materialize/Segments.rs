//! # Substitute::Materialize::Segments


/// Split a module identity into path segments.
pub(crate) fn Fn(Module:&str) -> Vec<String> {
	Module
		.replace('\\', "/")
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.map(|Each| Each.to_string())
		.collect()
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
