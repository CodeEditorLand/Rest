//! # Test::Configure::Terminal::SchemaDefaultIsFlipped: `Terminal::Default` prepends its marker and rewrites the string default

/// `Terminal::Default` prepends its marker and rewrites the string default.
#[test]
pub fn Fn() {
	let Outcome = Configure::Terminal::Default::Fn(
		Schema,
		Configure::Terminal::Property::Const,
		"auto",
		"off",
		Configure::Terminal::Marker::Const,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert!(Outcome.starts_with(Configure::Terminal::Marker::Const));

	assert!(Outcome.contains("default: 'off'"));
}

use LibraryRest::Configure;

use crate::Support::{Schema::Const as Schema, Source::Const as Source};
