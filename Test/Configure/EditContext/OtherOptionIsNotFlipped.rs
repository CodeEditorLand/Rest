//! # Test::Configure::EditContext::OtherOptionIsNotFlipped: a registration for another option id is not changed

/// A registration for another option id is not changed.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::EditContext::Fn::Fn(
			&Source.replace("'editContext'", "'otherOption'"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
