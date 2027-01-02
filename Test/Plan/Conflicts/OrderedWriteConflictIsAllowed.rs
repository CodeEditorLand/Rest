//! # Test::Plan::Conflicts::OrderedWriteConflictIsAllowed: a declared order resolves a write conflict into two waves

/// A declared order resolves a write conflict into two waves.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[
			Pass("A", &[], &[], &["Y"]),
			Pass("B", &["A"], &[], &["Y"]),
		])
		.expect("a declared order resolves the conflict")
		.len(),
		2
	);
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
