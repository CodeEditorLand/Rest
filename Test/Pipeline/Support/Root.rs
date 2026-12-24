use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Selected::Fn as Selected;
use crate::Support::Write::Fn as Write;
use crate::Support::Tree::Fn as Tree;

/// A directory this test owns, empty on entry.
pub fn Fn(Name:&str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Pipeline").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}
