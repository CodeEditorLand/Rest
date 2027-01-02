//! # Test::Server::Staging::ASuccessfulSwapReplacesTheTreeAndRemovesThePreviousOne: a swap moves the staging tree into the final path and removes the previous one

/// A swap moves the staging tree into the final path and removes the previous
/// one.
#[test]
pub fn Fn() {
	let Fixture = Fixture::New("swap");

	let Final = Fixture.At("tree");

	let Staging = Fixture.At("tree.staging");

	let Previous = Fixture.At("tree.previous");

	Write(&Path::new(&Final).join("old.txt"), "old");

	Write(&Path::new(&Staging).join("new.txt"), "new");

	LibraryRest::Server::Staging::Swap::Fn(&Final, &Staging, &Previous)
		.expect("swaps");

	assert!(Path::new(&Final).join("new.txt").exists());

	assert!(!Path::new(&Final).join("old.txt").exists());

	assert!(!Path::new(&Staging).exists());

	assert!(!Path::new(&Previous).exists());
}

use std::path::{Path, PathBuf};

use crate::Support::{
	Fixture::SupportFixtureRow as Fixture,
	Write::Fn as Write,
};
