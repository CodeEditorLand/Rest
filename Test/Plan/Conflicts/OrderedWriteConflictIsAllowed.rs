use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;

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
