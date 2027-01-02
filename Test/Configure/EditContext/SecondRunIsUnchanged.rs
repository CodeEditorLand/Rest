//! # Test::Configure::EditContext::SecondRunIsUnchanged: a second `EditContext::Fn` run returns `Ok(None)`

/// A second `EditContext::Fn` run returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::EditContext::Fn::Fn(
			&Configure::EditContext::Fn::Fn(Source, "editorOptions.js")
				.expect("the module parses")
				.expect("the option is present"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
