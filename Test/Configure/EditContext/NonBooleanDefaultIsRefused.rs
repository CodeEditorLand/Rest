//! # Test::Configure::EditContext::NonBooleanDefaultIsRefused: a non-boolean default is refused with an error rather than overwritten

/// A non-boolean default is refused with an error rather than overwritten.
#[test]
pub fn Fn() {
	assert!(
		Configure::EditContext::Fn::Fn(
			&Source.replace("    true,", "    maybe,"),
			"editorOptions.js"
		)
		.is_err(),
		"a non-boolean default is not overwritten"
	);
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
