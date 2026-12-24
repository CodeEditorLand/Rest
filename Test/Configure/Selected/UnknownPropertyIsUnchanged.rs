use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

/// A schema without the configured property returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::Terminal::Default::Fn(
			Schema,
			"terminal.integrated.other",
			"auto",
			"off",
			Configure::Terminal::Marker::Const,
		)
		.expect("the module parses"),
		None
	);
}
