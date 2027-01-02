//! # Test::Server::Support::Write: write one file, creating its parent directories

/// Write one file, creating its parent directories.
pub fn Fn(At: &Path, Body: &str) {
	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).expect("parent");
		},

		None => {},
	}

	std::fs::write(At, Body).expect("write");
}

use std::path::{Path, PathBuf};

use crate::Support::Fixture::SupportFixtureRow as Fixture;
