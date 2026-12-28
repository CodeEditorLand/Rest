//! # Substitute::Select::Normalise

/// One spelling of a module path: forward slashes, no leading `./`.
pub(crate) fn Fn(Module:&str) -> std::borrow::Cow<'_, str> {

	let Replaced = if Module.contains('\\') {
		Cow::Owned(Hosted::Path::Slash::Fn(Module))
	} else {
		Cow::Borrowed(Module)
	};

	use std::borrow::Cow;

	match Replaced.strip_prefix("./") {
		Some(Stripped) => Cow::Owned(Stripped.to_string()),

		None => Replaced,
	}
}

use crate::Substitute::Type;
