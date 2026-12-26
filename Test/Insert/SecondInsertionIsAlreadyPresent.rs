/// A second insertion of the same payload reports `AlreadyPresent`.
#[test]
pub fn Fn() {

	assert_eq!(
		Insert::Fn::Fn(
			&(match Insert::Fn::Fn(
				"const a = 1;\n",

				"const a = 1;",

				"call();",

				"/* __LAND_MARK__ */",
			) {
				Insert::Outcome::Enum::Inserted(Each) => Each,

				Other => {
					panic!("expected an insertion, got {:?}", Other);
				},
			}),

			"const a = 1;",

			"call();",

			"/* __LAND_MARK__ */"
		),

		Insert::Outcome::Enum::AlreadyPresent
	);
}

use LibraryRest::Insert;
