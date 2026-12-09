//! # Test::Insert: the anchor is named, and its absence is reported
//!
//! ## What this is
//!
//! `Insert::Fn` over the two shapes Output inserts: an import at the top of a
//! module and a call after a statement.
//!
//! ## Why it exists
//!
//! The transform this replaces matched a regex and returned `Unchanged` when
//! the anchor had moved, so an upstream rename removed the insertion with no
//! diagnostic. `AbsentAnchorIsReported` is that case made loud.
//!
//! ## What it refuses
//!
//! - A shape-only assertion: the whole result is compared.
//! - A second insertion that duplicates the payload.

use Library::Insert;

#[test]
fn PayloadFollowsTheAnchor() {
	let Outcome = Insert::Fn(
		"const instantiationService = workbench.startup();\n",
		"const instantiationService = workbench.startup();",
		"ExposeAccessor(instantiationService);",
		"/* __LAND_EXPOSE_ACCESSOR__ */",
	);

	assert_eq!(
		Outcome,
		Insert::Outcome::Inserted(
			concat!(
				"const instantiationService = workbench.startup();\n",
				"/* __LAND_EXPOSE_ACCESSOR__ */\n",
				"ExposeAccessor(instantiationService);\n",
			)
			.to_string()
		)
	);
}

#[test]
fn SecondInsertionIsAlreadyPresent() {
	let First = match Insert::Fn(
		"const a = 1;\n",
		"const a = 1;",
		"call();",
		"/* __LAND_MARK__ */",
	) {
		Insert::Outcome::Inserted(Each) => Each,

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	};

	assert_eq!(
		Insert::Fn(&First, "const a = 1;", "call();", "/* __LAND_MARK__ */"),
		Insert::Outcome::AlreadyPresent
	);
}

#[test]
fn AbsentAnchorIsReported() {
	assert_eq!(
		Insert::Fn(
			"const b = 2;\n",
			"const a = 1;",
			"call();",
			"/* __LAND_MARK__ */"
		),
		Insert::Outcome::Absent("const a = 1;".to_string())
	);
}

#[test]
fn ImportAtTheTopOfAModule() {
	let Outcome = Insert::Fn(
		"import { A } from './a.js';\nconst b = 2;\n",
		"import { A } from './a.js';",
		"import { B } from './b.js';",
		"/* __LAND_IMPORT__ */",
	);

	match Outcome {
		Insert::Outcome::Inserted(Each) => {
			assert!(Each.contains("import { B } from './b.js';"));

			assert!(Each.starts_with(
				"import { A } from './a.js';\n/* __LAND_IMPORT__ */"
			));
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
}

/// Two occurrences of the anchor are refused, not resolved by order.
#[test]
fn AmbiguousAnchorIsRefused() {
	let Code = "a.then(() => 1);\nb.then(() => 1);\n";

	assert_eq!(
		Insert::Fn(Code, ".then(() => 1)", ".catch()", "/* stamp */"),
		Insert::Outcome::Ambiguous(2)
	);
}

/// One occurrence still inserts, so the refusal is about ambiguity only.
#[test]
fn SingleAnchorStillInserts() {
	match Insert::Fn(
		"a.then(() => 1);\n",
		".then(() => 1)",
		".catch()",
		"/* stamp */",
	) {
		Insert::Outcome::Inserted(Each) => {
			assert!(Each.contains(".catch()"));
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
}
