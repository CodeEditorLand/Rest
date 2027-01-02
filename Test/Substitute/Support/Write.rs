//! # Test::Substitute::Support::Write: write one fixture module, creating its parent directories

/// Write one fixture module, creating its parent directories.
pub fn Fn(Root: &std::path::Path, Module: &str, Text: &str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, Text).expect("the module is written");
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
};
