//! # Test::Helper::Support::Fixture: the fixture, as a real file beside this test

/// The fixture, as a real file beside this test.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Test")
		.join("Helper")
		.join("Service.ts")
}

use std::path::{Path, PathBuf};

use LibraryRest::{Compiler, Configuration, Inline};

use crate::Support::Emitted::Fn as Emitted;
