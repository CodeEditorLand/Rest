/// An ordinary operation is allowed by `Review`.
#[test]
pub fn Fn() {

	assert_eq!(Policy::Review::Fn("Replace"), Policy::Decision::Enum::Allow);
}

use LibraryRest::Policy;
