//! # Test::Insert::ImportAtTheTopOfAModule: an import anchor at the start of the module keeps the payload on its own line after it

/// An import anchor at the start of the module keeps the payload on its own
/// line after it.
#[test]
pub fn Fn() {
	match Insert::Fn::Fn(
		"import { A } from './a.js';\nconst b = 2;\n",
		"import { A } from './a.js';",
		"import { B } from './b.js';",
		"/* __LAND_IMPORT__ */",
	) {
		Insert::Outcome::InsertOutcomeEnum::Inserted(Each) => {
			assert!(Each.contains("import { B } from './b.js';"));

			assert!(
				Each.starts_with(
					"import { A } from './a.js';\n/* __LAND_IMPORT__ payload:"
				),
				"{}",
				Each
			);
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
}

use LibraryRest::Insert;
