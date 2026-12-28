/// Text that does not parse returns an error.
#[test]
pub fn Fn() {

	assert!(Hoist::Fn::Fn("function (").is_err());
}

use LibraryRest::Hoist;
