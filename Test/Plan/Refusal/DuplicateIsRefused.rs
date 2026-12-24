use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;

/// Two passes with the same identity are refused as `Duplicate`.
#[test]
pub fn Fn() {
	assert_eq!(
		Plan::Fn::Fn(&[Pass("A", &[], &[], &[]), Pass("A", &[], &[], &[])]),
		Err(Plan::Refusal::Enum::Duplicate("A".to_string()))
	);
}
