use LibraryRest::Configure;

use crate::Support::Source::Const as Source;
use crate::Support::Schema::Const as Schema;

/// A matching property with no `default` member returns `Ok(None)`.
#[test]
pub fn Fn() {
	assert_eq!(
		Configure::Terminal::Default::Fn(
			"export const C = { 'terminal.integrated.gpuAcceleration': { \
			 type: 'string' } };\n",
			Configure::Terminal::Property::Const,
			"auto",
			"off",
			Configure::Terminal::Marker::Const,
		)
		.expect("the module parses"),
		None
	);
}
