//! # Test::Configure::EditContext::ParseErrorIsRefused: a source that does not parse is refused with an error

/// A source that does not parse is refused with an error.
#[test]
pub fn Fn() {
	assert!(
		Configure::EditContext::Fn::Fn("register(new ", "editorOptions.js")
			.is_err()
	);
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
