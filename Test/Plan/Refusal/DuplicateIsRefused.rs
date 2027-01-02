//! # Test::Plan::Refusal::DuplicateIsRefused: two passes with the same identity are refused as `Duplicate`

/// Two passes with the same identity are refused as `Duplicate`.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[Pass("A", &[], &[], &[]), Pass("A", &[], &[], &[])]),
		Err(Plan::Refusal::PlanRefusalEnum::Duplicate("A".to_string()))
	);
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
