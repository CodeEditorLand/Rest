//! # Test::Apply::Support::Root: a directory this test owns, empty on entry

/// A directory this test owns, empty on entry.
pub fn Fn(Name: &str) -> PathBuf {
	let Path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Apply").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
