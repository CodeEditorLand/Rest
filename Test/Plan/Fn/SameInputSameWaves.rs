use bbtree::unsync::BBTreeSet;

use LibraryRest::Plan;

use crate::Support::Pass::Fn as Pass;
use crate::Support::Wave::Fn as Wave;
use crate::Support::Names::Fn as Names;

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
