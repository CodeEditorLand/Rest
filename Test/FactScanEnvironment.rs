//! # Test::FactScanEnvironment: the Fact walk over the pinned Editor source
//!
//! ## Contract
//!
//! - `LibraryRest::Fact::Scan::File::Fn(<Editor src root>)` returns product
//!   `.ts`/`.tsx` files from the pinned upstream checkout at
//!   `Dependency/Microsoft/Dependency/Editor/src`.
//! - `MUST` exclude every returned relative path with a `test`, `tests` or
//!   `__tests__` segment or a `*.test.ts` / `*.test.tsx` / `*.test.mts` name
//!   (mechanism: `File::Is_Test`).
//! - `MUST` include `vs/platform/instantiation/common/instantiation.ts`.
//! - `Recursor_Poisoned_Tree`: a scratch tree poisoned with a test path, a
//!   non-TypeScript file and a syntax-error module is walked to completion:
//!   product files are selected, test/non-TS skipped, the walk order is
//!   deterministic, and `Scan::Collect::Fn` counts the broken module as
//!   `Skipped` with `Scanned == 0` (mechanism: `File::Fn`, `Collect::Fn`).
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

#[path = "FactScanEnvironment/Support.rs"]
pub mod Support;
#[path = "FactScanEnvironment/ScanFileWalkExcludesTestFixturesOnPinnedEditorSource.rs"]
pub mod ScanFileWalkExcludesTestFixturesOnPinnedEditorSource;
#[path = "FactScanEnvironment/RecursorPoisonedTree.rs"]
pub mod RecursorPoisonedTree;
