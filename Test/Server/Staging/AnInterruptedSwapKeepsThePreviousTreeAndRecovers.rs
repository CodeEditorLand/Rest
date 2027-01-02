//! # Test::Server::Staging::AnInterruptedSwapKeepsThePreviousTreeAndRecovers: `Recover` restores the previous tree when the final tree is absent, and is a no-op when it exists

/// `Recover` restores the previous tree when the final tree is absent, and is
/// a no-op when it exists.
#[test]
pub fn Fn() {
	let Fixture = Fixture::New("recover");

	let Final = Fixture.At("tree");

	let Previous = Fixture.At("tree.previous");

	// The state a kill between the two renames leaves: the previous tree is
	// under `Previous` and `Final` does not exist.
	Write(&Path::new(&Previous).join("prev.txt"), "prev");

	LibraryRest::Server::Staging::Recover::Fn(&Final, &Previous)
		.expect("recovers");

	assert!(Path::new(&Final).join("prev.txt").exists());

	assert!(!Path::new(&Previous).exists());

	// Calling it again is a no-op: a live tree is never overwritten by an old
	// one.
	Write(&Path::new(&Final).join("live.txt"), "live");

	LibraryRest::Server::Staging::Recover::Fn(&Final, &Previous)
		.expect("no-op");

	assert!(Path::new(&Final).join("live.txt").exists());
}

use std::path::{Path, PathBuf};

use crate::Support::{
	Fixture::SupportFixtureRow as Fixture,
	Write::Fn as Write,
};
