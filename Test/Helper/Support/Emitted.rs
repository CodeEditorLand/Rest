use std::path::{Path, PathBuf};

use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Inline;

use crate::Support::Fixture::Fn as Fixture;

/// Where the emitted JavaScript lands, so it can be inspected after a run.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_TARGET_TMPDIR")).join("Helper").join("Service.js")
}
