//! # Test::Plan::Refusal::MissingPredecessorIsRefused: a pass naming an undeclared predecessor is refused with both identities

/// A pass naming an undeclared predecessor is refused with both identities.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[Pass("A", &["Ghost"], &[], &[])]),
		Err(Plan::Refusal::PlanRefusalEnum::MissingPredecessor {
			Pass: "A".to_string(),

			Predecessor: "Ghost".to_string(),
		})
	);
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
