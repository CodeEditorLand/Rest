//! # Test::Artifact::Support::Root: a directory this test owns, empty on entry

/// A directory this test owns, empty on entry.
pub fn Fn(Name: &str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Artifact").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::{
	Conflict::Fn as Conflict,
	File::Fn as File,
	Published::Fn as Published,
	Unchanged::Fn as Unchanged,
};
