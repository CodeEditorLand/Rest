/// A sensitive operation with no grants is refused.
#[test]
pub fn Fn() {

	assert_eq!(
		Policy::Permit::Fn("StripWebviewIframeSandbox", &[]),

		Policy::Decision::Enum::Refuse
	);
}

use LibraryRest::Policy;
