//! # Test::Configure::Selected::UnknownPropertyIsUnchanged: a schema without the configured property returns `Ok(None)`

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

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
