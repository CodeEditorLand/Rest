/// A second `Terminal::Default` run returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::Terminal::Default::Fn(
			&Configure::Terminal::Default::Fn(
				Schema,
				Configure::Terminal::Property::Const,
				"auto",
				"off",
				Configure::Terminal::Marker::Const,
			)
			.expect("the module parses")
			.expect("the property is present"),
			Configure::Terminal::Property::Const,
			"auto",
			"off",
			Configure::Terminal::Marker::Const,
		)
		.expect("the module parses"),
		None
	);
}

use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;
