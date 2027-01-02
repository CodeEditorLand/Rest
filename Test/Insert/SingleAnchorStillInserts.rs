//! # Test::Insert::SingleAnchorStillInserts: one occurrence still inserts, so the refusal is about ambiguity only

/// One occurrence still inserts, so the refusal is about ambiguity only.
#[test]
pub fn Fn() {
	match Insert::Fn::Fn(
		"a.then(() => 1);\n",
		".then(() => 1)",
		".catch()",
		"/* stamp */",
	) {
		Insert::Outcome::InsertOutcomeEnum::Inserted(Each) => {
			assert!(Each.contains(".catch()"));
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
}

use LibraryRest::Insert;
