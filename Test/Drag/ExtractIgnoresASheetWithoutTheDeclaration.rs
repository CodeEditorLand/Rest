//! # Test::Drag::ExtractIgnoresASheetWithoutTheDeclaration: a sheet without the declaration yields two empty lists

/// A sheet without the declaration yields two empty lists.
#[test]
pub fn Fn() {
	let Dir = tempfile::tempdir().expect("the temp directory is created");

	std::fs::write(Dir.path().join("Plain.css"), ".plain { color: blue; }\n")
		.expect("the fixture is written");

	let Selectors = Drag::Extract::Fn(Dir.path());

	assert!(Selectors.Drag.is_empty());

	assert!(Selectors.NoDrag.is_empty());
}

use LibraryRest::Rewrite::Shapes::Drag;

use crate::Support::CSS::Const as CSS;
