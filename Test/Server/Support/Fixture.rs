//! # Test::Server::Support::Fixture: a scratch directory removed when the test ends

#[path = "Fixture/At.rs"]
pub mod At;

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Fixture/New.rs"]
pub mod New;

/// A scratch directory removed when the test ends.
pub struct SupportFixtureRow {
	/// The scratch directory this fixture owns.
	Root: PathBuf,
}

use std::path::{Path, PathBuf};

use crate::Support::Write::Fn as Write;
