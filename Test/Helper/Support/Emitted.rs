//! # Test::Helper::Support::Emitted: where the emitted JavaScript lands, so it can be inspected after a run

/// Where the emitted JavaScript lands, so it can be inspected after a run.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_TARGET_TMPDIR")).join("Helper").join("Service.js")
}

use std::path::{Path, PathBuf};

use LibraryRest::{Compiler, Configuration, Inline};

use crate::Support::Fixture::Fn as Fixture;
