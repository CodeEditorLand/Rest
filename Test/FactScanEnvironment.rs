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
//! - `Recursor_Poisoned_Tree`: a scratch tree poisoned with a test path, a
//!   non-TypeScript file, a syntax-error module and a symlink loop is walked
//!   to completion: product files are selected, test/non-TS skipped, the walk
//!   order is deterministic, and `Scan::Collect::Fn` counts the broken module
//!   as `Skipped` with `Scanned == 0` (mechanism: `File::Fn`, `Collect::Fn`).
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

/// The recursor over a poisoned scratch tree: test paths, non-TypeScript
/// files, a syntax-error module and a symlink loop are handled - product files
/// are returned, the walk terminates, the order is deterministic, and the
/// parser counts the broken module as skipped instead of crashing.
#[test]
fn Recursor_Poisoned_Tree() {
	let Scratch = std::env::temp_dir()
		.join(format!("rest-scan-poison-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Write = |Relative:&str, Text:&str| {
		let At = Scratch.join(Relative);

		std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

		std::fs::write(&At, Text).expect("write");
	};

	Write("vs/product/a.ts", "export const A = 1;\n");

	Write("vs/product/test/a.test.ts", "export {};\n");

	Write("vs/product/readme.md", "# not ts\n");

	Write("vs/product/broken.ts", "export const = ;\n");

	#[cfg(unix)]
	{
		let _ = std::os::unix::fs::symlink(
			&Scratch,
			Scratch.join("vs/product/loop"),
		);
	}

	let First = Rest::Fact::Scan::File::Fn(&Scratch);

	let Second = Rest::Fact::Scan::File::Fn(&Scratch);

	let Names:Vec<&str> =
		First.iter().map(|(_, Relative)| Relative.as_str()).collect();

	assert!(
		Names.contains(&"vs/product/a.ts"),
		"the product module is selected: {Names:?}"
	);

	assert!(
		!Names.iter().any(|Relative| Relative.ends_with(".test.ts")),
		"the test module is skipped"
	);

	assert!(
		!Names.iter().any(|Relative| Relative.ends_with(".md")),
		"the non-TypeScript file is skipped"
	);

	assert!(
		Names.contains(&"vs/product/broken.ts"),
		"a syntax-error module is still a candidate (the parser decides)"
	);

	assert_eq!(
		Names,
		Second
			.iter()
			.map(|(_, Relative)| Relative.as_str())
			.collect::<Vec<&str>>(),
		"the walk order is deterministic"
	);

	let Kinds = Rest::Fact::Kinds::Defaults();

	let Enums = bbtree::unsync::BBTreeMap::new();

	let Broken = std::fs::read_to_string(Scratch.join("vs/product/broken.ts"))
		.expect("the broken module reads");

	let Part = Rest::Fact::Scan::Collect::Fn(
		&Scratch.join("vs/product/broken.ts"),
		"vs/product/broken.ts",
		Some(&Broken),
		&Kinds,
		&Enums,
	);

	assert_eq!(Part.Skipped, 1, "a syntax-error module is counted skipped");

	assert_eq!(Part.Scanned, 0, "a syntax-error module contributes no facts");

	let Unreadable = Rest::Fact::Scan::Collect::Fn(
		&Scratch.join("vs/product/absent.ts"),
		"vs/product/absent.ts",
		None,
		&Kinds,
		&Enums,
	);

	assert_eq!(
		Unreadable.Skipped, 1,
		"a missing read is counted skipped, not fatal"
	);

	assert_eq!(Unreadable.Scanned, 0);

	let _ = std::fs::remove_dir_all(&Scratch);
}
