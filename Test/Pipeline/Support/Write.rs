//! # Test::Pipeline::Support::Write: write one fixture module

/// Write one fixture module.
pub fn Fn(Root: &Path, Module: &str, Text: &str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Root::Fn as Root,
	Selected::Fn as Selected,
	Tree::Fn as Tree,
};
