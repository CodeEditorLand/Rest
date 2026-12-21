//! # Test::FactScanEnvironment: the Fact walk over the pinned Editor source
//!
//! ## Contract
//!
//! - `Rest::Fact::Scan::File::Fn(<Editor src root>)` returns product
//!   `.ts`/`.tsx` files from the pinned upstream checkout at
//!   `Dependency/Microsoft/Dependency/Editor/src`.
//! - `MUST` exclude every returned relative path with a `test`, `tests` or
//!   `__tests__` segment or a `*.test.ts` / `*.test.tsx` / `*.test.mts` name
//!   (mechanism: `File::Is_Test`).
//! - `MUST` include `vs/platform/instantiation/common/instantiation.ts`.
//! - Refuses a missing pinned tree as a pass: the known product path is absent
//!   (mechanism: `assert!` on the known path).
//!
//! ## Limits
//!
//! - Environment test on the real pinned Editor source; it walks the tree but
//!   does not read or parse file contents.
//! - Asserts the exclusion predicate and one known product path, not the exact
//!   file count.
//!
//! Because: the fixture walk test uses an empty scratch tree; this test proves
//! the same selection on the actual upstream source the scan reads.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

/// The pinned VS Code TypeScript source root.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

/// The real Editor walk skips test fixtures and keeps product source.
#[test]
fn ScanFileWalkExcludesTestFixturesOnPinnedEditorSource() {
	let Root = Upstream();

	assert!(Root.is_dir(), "pinned Editor source exists: {}", Root.display());

	let Found = Rest::Fact::Scan::File::Fn(&Root);

	let Names:Vec<&str> =
		Found.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/platform/instantiation/common/instantiation.ts"),
		"known product file is selected: {} candidates",
		Names.len()
	);

	for Relative in Names {
		let Segments:Vec<&str> = Relative.split('/').collect();

		assert!(
			!Segments
				.iter()
				.any(|Each| matches!(*Each, "test" | "tests" | "__tests__")),
			"test directory segment must be skipped: {Relative}"
		);

		let Name = Segments.last().copied().unwrap_or("");

		assert!(
			!Name.ends_with(".test.ts")
				&& !Name.ends_with(".test.tsx")
				&& !Name.ends_with(".test.mts"),
			"test file name must be skipped: {Relative}"
		);
	}
}
