use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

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
