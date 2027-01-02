//! # Test::Pipeline::SecondRunWritesNothing: a second run writes nothing, refuses nothing and reports eight unchanged

/// A second run writes nothing, refuses nothing and reports eight unchanged.
#[test]
pub fn Fn() {
	let Root = Root("Second");

	Tree(&Root);

	let Policy = LibraryRest::Apply::Policy::ApplyPolicy {
		Bundled: false,

		Configure: &LibraryRest::Configure::Witness::Fn(),

		Contracts: &Selected(),

		Defines: &[],

		Disable: &LibraryRest::Disable::Witness::Fn(),

		Drag: None,

		Sequential: &LibraryRest::Sequential::Witness::Fn(),

		Services: &[],

		Skip: false,

		SkipUI: false,
	};

	Apply::Configured::Fn(&Root, &Policy);

	let Report = Apply::Configured::Fn(&Root, &Policy);

	assert!(Report.Written.is_empty(), "{:?}", Report.Written);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	assert_eq!(Report.Unchanged, 8);
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Root::Fn as Root,
	Selected::Fn as Selected,
	Tree::Fn as Tree,
	Write::Fn as Write,
};
