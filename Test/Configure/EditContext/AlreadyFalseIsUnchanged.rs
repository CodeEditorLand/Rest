//! # Test::Configure::EditContext::AlreadyFalseIsUnchanged: a registration whose default is already false is left unchanged

/// A registration whose default is already false is left unchanged.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::EditContext::Fn::Fn(
			&Source.replace("    true,", "    false,"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
