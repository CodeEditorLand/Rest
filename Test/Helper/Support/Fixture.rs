use std::path::{Path, PathBuf};

use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Inline;

use crate::Support::Emitted::Fn as Emitted;

/// The fixture, as a real file beside this test.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Test")
		.join("Helper")
		.join("Service.ts")
}
