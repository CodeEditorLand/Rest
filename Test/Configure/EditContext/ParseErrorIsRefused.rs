use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

/// A source that does not parse is refused with an error.
#[test]
pub fn Fn() {
	assert!(
		Configure::EditContext::Fn::Fn("register(new ", "editorOptions.js")
			.is_err()
	);
}
