//! # Test::Plan::Fn::IndependentPassesShareOneWave: two passes with disjoint resources share one wave

/// Two passes with disjoint resources share one wave.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[
			Pass("A", &[], &["X"], &["Y"]),
			Pass("B", &[], &["Z"], &["W"]),
		])
		.expect("disjoint passes plan"),
		vec![vec!["A".to_string(), "B".to_string()]]
	);
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
