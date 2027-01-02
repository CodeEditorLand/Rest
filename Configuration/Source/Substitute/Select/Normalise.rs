//! # Substitute::Select::Normalise: one spelling of a module path: forward slashes, no leading `./`

/// One spelling of a module path: forward slashes, no leading `./`.
pub(crate) fn Fn(Module: &str) -> std::borrow::Cow<'_, str> {
	let Replaced = if Module.contains('\\') {
		Cow::Owned(Spatial::Path::Slash::Fn(Module))
	} else {
		Cow::Borrowed(Module)
	};

	match Replaced.strip_prefix("./") {
		Some(Stripped) => Cow::Owned(Stripped.to_string()),

		None => Replaced,
	}
}

use std::borrow::Cow;

use crate::Substitute::Type;
