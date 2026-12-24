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

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;
