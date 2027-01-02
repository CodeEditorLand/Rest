//! # Test::Plan::Fn::DeclaredEdgeSplitsWaves: a declared `After` edge puts the predecessor in an earlier wave

/// A declared `After` edge puts the predecessor in an earlier wave.
#[test]
pub fn Fn() {
	let Waves = Plan::Fn::Fn(&[
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &["A"], &["Y"], &["Z"]),
	])
	.expect("an ordered pair plans");

	assert_eq!(Waves.len(), 2);

	assert_eq!(Names(&Waves[0]), Wave(&["A"]));

	assert_eq!(Names(&Waves[1]), Wave(&["B"]));
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
