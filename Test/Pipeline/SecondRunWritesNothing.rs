use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Selected::Fn as Selected;
use crate::Support::Root::Fn as Root;
use crate::Support::Write::Fn as Write;
use crate::Support::Tree::Fn as Tree;

/// A second run writes nothing, refuses nothing and reports eight unchanged.
#[test]
pub fn Fn() {
	let Root = Root("Second");

	Tree(&Root);

	let Policy = LibraryRest::Apply::Policy::Struct {
		Bundled:false,

		Configure:&LibraryRest::Configure::Witness::Fn(),

		Contracts:&Selected(),

		Defines:&[],

		Disable:&LibraryRest::Disable::Witness::Fn(),

		Drag:None,

		Sequential:&LibraryRest::Sequential::Witness::Fn(),

		Services:&[],

		Skip:false,

		SkipUI:false,
	};

	Apply::Configured::Fn(&Root, &Policy);

	let Report = Apply::Configured::Fn(&Root, &Policy);

	assert!(Report.Written.is_empty(), "{:?}", Report.Written);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert_eq!(Report.Unchanged, 8);
}
