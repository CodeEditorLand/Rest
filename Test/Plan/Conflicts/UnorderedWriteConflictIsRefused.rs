//! # Test::Plan::Conflicts::UnorderedWriteConflictIsRefused: two unordered writers of one resource are refused with the overlapping resource named

/// Two unordered writers of one resource are refused with the overlapping
/// resource named.
#[test]
pub fn Fn() {
	match Plan::Fn::Fn(&[
		Pass("A", &[], &[], &["Y"]),
		Pass("B", &[], &[], &["Y"]),
	]) {
		Err(Plan::Refusal::PlanRefusalEnum::UnorderedConflict {
			Left,
			Right,
			Resources,
		}) => {
			assert_eq!(Left, "A");

			assert_eq!(Right, "B");

			assert_eq!(Resources, Wave(&["Y"]));
		},

		_ => {
			panic!("two unordered writers must be refused");
		},
	}
}

use bbtree::unsync::BBTreeSet;
use LibraryRest::Plan;

use crate::Support::{Names::Fn as Names, Pass::Fn as Pass, Wave::Fn as Wave};
