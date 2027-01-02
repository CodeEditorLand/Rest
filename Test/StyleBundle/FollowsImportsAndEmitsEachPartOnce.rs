//! # Test::StyleBundle::FollowsImportsAndEmitsEachPartOnce: the shared sheet is emitted once and every part is present

/// The shared sheet is emitted once and every part is present.
#[test]
pub fn Fn() {
	let (Entry, Root) = Fixtures();

	let Compiled = Bundle::Fn(&Entry, false, Targets::default())
		.expect("the bundle compiles");

	assert_eq!(
		Compiled.Code.matches(".Shared").count(),
		1,
		"the shared part is emitted once, not twice: {}",
		Compiled.Code
	);

	assert!(
		Compiled.Code.contains(".Part") && Compiled.Code.contains(".Entry"),
		"every part is present: {}",
		Compiled.Code
	);

	Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use lightningcss::targets::Targets;
use LibraryRest::Style::Bundle;
use TestSupport::Scratch;

use crate::Support::Fixtures::Fn as Fixtures;
