//! # Test::Server::Staging::AFirstSwapIntoAnAbsentTreeSucceeds: a swap into an absent final tree succeeds

/// A swap into an absent final tree succeeds.
#[test]
pub fn Fn() {
	let Fixture = Fixture::New("first");

	let Final = Fixture.At("tree");

	let Staging = Fixture.At("tree.staging");

	let Previous = Fixture.At("tree.previous");

	Write(&Path::new(&Staging).join("new.txt"), "new");

	LibraryRest::Server::Staging::Swap::Fn(&Final, &Staging, &Previous)
		.expect("swaps");

	assert!(Path::new(&Final).join("new.txt").exists());

	assert!(!Path::new(&Staging).exists());
}

use std::path::{Path, PathBuf};

use crate::Support::{
	Fixture::SupportFixtureRow as Fixture,
	Write::Fn as Write,
};
