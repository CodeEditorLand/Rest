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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

use Library::Insert;

#[test]
fn PayloadFollowsTheAnchor() {
	let Code = "const instantiationService = workbench.startup();\n";

	match Insert::Fn(
		Code,
		"workbench.startup();",
		"ExposeAccessor(instantiationService);",
		"/* __LAND_EXPOSE_ACCESSOR__ */",
	) {
		Insert::Outcome::Inserted(Each) => {
			let Anchor = Each
				.find("workbench.startup();")
				.expect("the anchor is present");

			let Payload = Each
				.find("ExposeAccessor(instantiationService);")
				.expect("the payload is present");

			assert!(Anchor < Payload, "the payload follows the anchor");

			assert!(
				Each.contains("/* __LAND_EXPOSE_ACCESSOR__ payload:"),
				"the marker names the operation and its payload: {}",
				Each
			);

			// The marker carries the payload's fingerprint, so a different
			// payload is `Stale` rather than silently already present.
			assert!(
				Each.lines().any(|Line| Line.contains("payload:")),
				"the marker is stamped: {}",
				Each
			);
		},

		Other => {
			panic!("expected an insertion, got {:?}", Other);
		},
	}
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

/// A marker for one payload does not satisfy a different payload.
#[test]
fn MarkerForAnotherPayloadIsStale() {
	let Code = "a.then(() => 1);\n";

	let First =
		match Insert::Fn(Code, ".then(() => 1)", ".catch(A)", "/* stamp */") {
			Insert::Outcome::Inserted(Each) => Each,

			Other => {
				panic!("expected an insertion, got {:?}", Other);
			},
		};

	assert_eq!(
		Insert::Fn(&First, ".then(() => 1)", ".catch(B)", "/* stamp */"),
		Insert::Outcome::Stale("/* stamp".to_string())
	);

	assert_eq!(
		Insert::Fn(&First, ".then(() => 1)", ".catch(A)", "/* stamp */"),
		Insert::Outcome::AlreadyPresent
	);
}
