/// A marker for one payload does not satisfy a different payload.
#[test]
pub fn Fn() {

	let First = match Insert::Fn::Fn(
		"a.then(() => 1);\n",

		".then(() => 1)",

		".catch(A)",

		"/* stamp */",
	) {
		Insert::Outcome::Enum::Inserted(Each) => Each,

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	};

	assert_eq!(
		Insert::Fn::Fn(&First, ".then(() => 1)", ".catch(B)", "/* stamp */"),

		Insert::Outcome::Enum::Stale("/* stamp".to_string())
	);

	assert_eq!(
		Insert::Fn::Fn(&First, ".then(() => 1)", ".catch(A)", "/* stamp */"),

		Insert::Outcome::Enum::AlreadyPresent
	);
}

use LibraryRest::Insert;
