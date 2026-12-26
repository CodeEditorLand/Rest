/// An ordinary operation is allowed with no grants.
#[test]
pub fn Fn() {

	assert_eq!(
		Policy::Permit::Fn("Replace", &[]),

		Policy::Decision::Enum::Allow
	);
}

use LibraryRest::Policy;
