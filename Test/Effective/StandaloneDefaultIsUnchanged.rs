//! # Test::Effective::StandaloneDefaultIsUnchanged: a standalone invocation keeps its own default, deliberately

/// A standalone invocation keeps its own default, deliberately.
#[test]
pub fn Fn() {
	assert_eq!(
		LibraryRest::Configuration::Request::Compiler::RequestCompilerRow::default().Target,

		"esnext"
	);
}

use LibraryRest::Configuration::Request::Effective;

use crate::Support::Editor::Fn as Editor;
