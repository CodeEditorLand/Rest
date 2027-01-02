//! # Test::Configure::Terminal::SelectedSchemaDispatchesToTerminal: a `Subject::Schema` selection reaches `Terminal::Default` through `Configure::Selected::Fn`

/// A `Subject::Schema` selection reaches `Terminal::Default` through
/// `Configure::Selected::Fn`.
#[test]
pub fn Fn() {
	let Selections = [Configure::Selection::ConfigureSelection {
		Subject: Configure::Subject::ConfigureSubject::Schema,

		Property: Configure::Terminal::Property::Const.to_string(),

		Module: "vs/workbench/contrib/terminal/common/terminalConfiguration.js"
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

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
