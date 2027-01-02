//! # Test::Apply::Support::Write: write the module under a root and return its path

/// Write the module under a root and return its path.
pub fn Fn(Root: &Path, Text: &str) -> PathBuf {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");

	Path
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Root::Fn as Root,
	Selected::Fn as Selected,
};
