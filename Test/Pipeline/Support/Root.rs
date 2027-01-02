//! # Test::Pipeline::Support::Root: a directory this test owns, empty on entry

/// A directory this test owns, empty on entry.
pub fn Fn(Name: &str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Pipeline").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Selected::Fn as Selected,
	Tree::Fn as Tree,
	Write::Fn as Write,
};
