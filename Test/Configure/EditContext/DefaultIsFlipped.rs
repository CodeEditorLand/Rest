/// `EditContext::Fn` prepends its marker and flips `editContext` to false.
#[test]
pub fn Fn() {
	let Outcome = Configure::EditContext::Fn::Fn(Source, "editorOptions.js")
		.expect("the module parses")
		.expect("the option is present");

	assert!(Outcome.starts_with(Configure::EditContext::Marker::Const));

	assert!(Outcome.contains("    'editContext',\n    false,"));

	assert!(!Outcome.contains("    true,"));
}

use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;
