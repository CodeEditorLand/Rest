//! # Test::Plan::Fn::SameInputSameWaves: the same pass set plans the same waves

/// The same pass set plans the same waves.
#[test]
pub fn Fn() {
	let Input = [
		Pass("A", &[], &["X"], &["Y"]),
		Pass("B", &["A"], &["Y"], &["Z"]),
		Pass("C", &[], &["Q"], &["R"]),
	];

	assert_eq!(Plan::Fn::Fn(&Input), Plan::Fn::Fn(&Input));
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
