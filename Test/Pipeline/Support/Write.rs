use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Selected::Fn as Selected;
use crate::Support::Root::Fn as Root;
use crate::Support::Tree::Fn as Tree;

/// Write one fixture module.
pub fn Fn(Root:&Path, Module:&str, Text:&str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");
}
