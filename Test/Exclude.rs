//! # Test::Exclude: fifteen families, three matcher kinds
//!
//! ## Contract
//!
//! - Suite over `Exclude::Family::Fn`, `Exclude::Path`, `Exclude::Content` and
//!   `Exclude::Pattern::Matches`: fifteen uniquely named families each carry at
//!   least one pattern; telemetry paths and subtrees, the `main.js` entry name
//!   and `ipcRenderer` content are owned; unrelated paths and plain modules are
//!   not; `**`, `*` and literal patterns match on segment boundaries.
//! - `MUST NOT` let `Exclude::Path` answer for a `Kind::Content` family
//!   (mechanism: `ContentFamilyNeedsText` asserts the returned kinds).
//! - `MUST NOT` match a suffix without a segment boundary (mechanism:
//!   `LiteralPatternKeepsItsBoundary`).
//!
//! ## Limits
//!
//! - Asserts the built-in families and representative patterns, not every
//!   pattern of every family.
//! - Uses fixed fixture strings; it does not read the retired exclude tree.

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

use Rest::Exclude;

/// The registry has fifteen unique families and each carries a pattern.
#[test]
fn FifteenFamilies() {
	let Families = Exclude::Family::Fn();

	assert_eq!(Families.len(), 15);

	for Each in &Families {
		assert!(!Each.Patterns.is_empty(), "{}", Each.Identity);
	}

	let Names:std::collections::BTreeSet<&str> =
		Families.iter().map(|Each| Each.Identity).collect();

	assert_eq!(Names.len(), 15);
}

/// A telemetry module path is owned by the `Telemetry` family.
#[test]
fn TelemetryPathIsOwned() {
	let Owned = Exclude::Path("vs/platform/telemetry/common/telemetry.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Telemetry"));
}

/// A path deeper in the telemetry subtree is owned by `Telemetry`.
#[test]
fn SubtreePrefixIsOwned() {
	let Owned = Exclude::Path("vs/platform/telemetry/browser/deep/module.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Telemetry"));
}

/// An editor model path is owned by no family.
#[test]
fn UnrelatedPathIsNotOwned() {
	assert!(Exclude::Path("vs/editor/common/model.js").is_empty());
}

/// The `main.js` entry name is owned by the `Bootstrap` family.
#[test]
fn EntryNameIsOwned() {
	let Owned = Exclude::Path("out/main.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Bootstrap"));
}

/// A path query does not answer for a content family, while a content query
/// finds `ChromiumIPC` from `ipcRenderer`.
#[test]
fn ContentFamilyNeedsText() {
	assert!(
		Exclude::Path("vs/platform/ipc/electron-browser/main.js")
			.iter()
			.all(|Each| Each.Kind != Exclude::Kind::Content),
		"a path query must not answer for a content family"
	);

	let Content = Exclude::Content("const renderer = ipcRenderer;");

	assert!(Content.iter().any(|Each| Each.Identity == "ChromiumIPC"));
}

/// A plain module with no matching content text is owned by no content family.
#[test]
fn PlainModuleHasNoContentFamily() {
	assert!(Exclude::Content("export const A = 1;").is_empty());
}

/// `**` spans any number of segments; the previous matcher treated it
/// literally.
#[test]
fn DoubleStarSpansSegments() {
	assert!(Exclude::Pattern::Matches(
		"vs/platform/test/common/foo.test.js",
		"**/test/**"
	));

	assert!(Exclude::Pattern::Matches("vs/test/a.js", "**/test/**"));

	assert!(!Exclude::Pattern::Matches(
		"vs/platform/common/foo.js",
		"**/test/**"
	));
}

/// A wildcard inside a segment matches that segment only.
#[test]
fn WildcardSegmentMatchesWithinOneSegment() {
	assert!(Exclude::Pattern::Matches(
		"vs/platform/electron-main/main.js",
		"**/electron-*/**"
	));

	assert!(!Exclude::Pattern::Matches(
		"vs/platform/electron-browser/main.js",
		"**/electron-main/**"
	));
}

/// A trailing `*` keeps its historic meaning: everything under the directory.
#[test]
fn TrailingStarIsASubtree() {
	assert!(Exclude::Pattern::Matches(
		"vs/workbench/contrib/surveys/browser/a.js",
		"/workbench/contrib/surveys/*"
	));

	assert!(Exclude::Pattern::Matches(
		"vs/workbench/contrib/surveys/browser/deep/a.js",
		"/workbench/contrib/surveys/*"
	));
}

/// A literal pattern still matches only on a segment boundary.
#[test]
fn LiteralPatternKeepsItsBoundary() {
	assert!(Exclude::Pattern::Matches(
		"vs/workbench/contrib/a/b.js",
		"contrib/a/b.js"
	));

	assert!(!Exclude::Pattern::Matches(
		"vs/workbench/contrib/xa/b.js",
		"contrib/a/b.js"
	));
}
