//! # Test::Apply::BinaryArtifactIsNotReadAsAModule: a non-JavaScript artifact under the root is not read as a module

/// A non-JavaScript artifact under the root is not read as a module.
#[test]
pub fn Fn() {
	let Root = Root("Binary");

	let Path = Root.join("vs/editor/common/icon.png");

	std::fs::create_dir_all(
		Path.parent().expect("the artifact has a directory"),
	)
	.expect("the directory is creatable");

	std::fs::write(&Path, [0x89u8, 0x50, 0x4E, 0x47, 0x00, 0xFF])
		.expect("the artifact is written");

	let Report = Apply::Fn::Fn(&Root, &[]);

	assert!(Report.Written.is_empty());

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Root::Fn as Root,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
