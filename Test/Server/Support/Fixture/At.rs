//! # Test::Server::Support::Fixture::At: a path inside the scratch directory, as a display string

impl SupportFixtureRow {
	/// A path inside the scratch directory, as a display string.
	pub fn At(&self, Name: &str) -> String {
		self.Root.join(Name).display().to_string()
	}
}

use std::path::{Path, PathBuf};

use super::SupportFixtureRow;
