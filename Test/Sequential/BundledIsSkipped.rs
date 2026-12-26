/// A bundled barrel is left `Unchanged`.
#[test]
pub fn Fn() {

	assert_eq!(
		Sequential::Fn::Fn(Barrel, true).expect("the module parses"),

		Sequential::Outcome::Enum::Unchanged
	);
}

use LibraryRest::Sequential;

use crate::Support::Barrel::Const as Barrel;
