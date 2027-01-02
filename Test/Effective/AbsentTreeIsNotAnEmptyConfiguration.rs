//! # Test::Effective::AbsentTreeIsNotAnEmptyConfiguration: a nonexistent editor root returns `None` rather than an empty config

/// A nonexistent editor root returns `None` rather than an empty config.
#[test]
pub fn Fn() {
	assert_eq!(
		Effective::Fn::Fn(std::path::Path::new("/nonexistent/editor")),
		None
	);
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
