use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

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
