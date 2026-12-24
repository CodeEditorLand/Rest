//! # Substitute::Select::Normalise

use crate::Substitute::Type;


/// One spelling of a module path: forward slashes, no leading `./`.
pub(crate) fn Fn(Module:&str) -> std::borrow::Cow<'_, str> {
	use std::borrow::Cow;

	let Replaced = if Module.contains('\\') {
		Cow::Owned(Module.replace('\\', "/"))
	} else {
		Cow::Borrowed(Module)
	};

	match Replaced.strip_prefix("./") {
		Some(Stripped) => Cow::Owned(Stripped.to_string()),

		None => Replaced,
	}
}
