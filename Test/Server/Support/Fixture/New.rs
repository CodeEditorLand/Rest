//! # Test::Server::Support::Fixture::New: create an empty scratch directory for one test

impl SupportFixtureRow {
	/// Create an empty scratch directory for one test.
	pub fn New(Name: &str) -> Self {
		let Root = Scratch::Dir::Fn("rest-server", Name);

		Self { Root }
	}
}

use std::path::{Path, PathBuf};

use TestSupport::Scratch;

use super::SupportFixtureRow;
