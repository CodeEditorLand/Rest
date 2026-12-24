use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

/// A `Subject::Schema` selection reaches `Terminal::Default` through
/// `Configure::Selected::Fn`.
#[test]
pub fn Fn() {
	let Selections = [Configure::Selection::Struct {
		Subject:Configure::Subject::Enum::Schema,

		Property:Configure::Terminal::Property::Const.to_string(),

		Module:"vs/workbench/contrib/terminal/common/terminalConfiguration.js"
			.to_string(),
	}];

	let Outcome = Configure::Selected::Fn(
		&Selections,
		"vs/workbench/contrib/terminal/common/terminalConfiguration.js",
		Schema,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert!(Outcome.starts_with(Configure::Terminal::Marker::Const));

	assert!(Outcome.contains("default: 'off'"));
}
