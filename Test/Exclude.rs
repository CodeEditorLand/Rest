//! # Test::Exclude: fifteen families, three matcher kinds
//!
//! ## What this is
//!
//! `Exclude::Family::Fn`, `Path` and `Content` over real patterns from
//! the retired `ESBuild/Exclude` tree: a telemetry module, a subtree, an entry
//! name, and a content pattern that is not a path at all.
//!
//! ## Why it exists
//!
//! The content families are the trap: `Chromium/IPC` lists `ipcRenderer`, not a
//! path, so a matcher that only sees a module path would report "not excluded"
//! for a file that plainly uses Electron IPC. `ContentFamilyNeedsText` asserts
//! that the path query refuses to answer for those families.
//!
//! ## What it refuses
//!
//! - A count without content: every family must carry at least one pattern.
//! - A suffix match without a segment boundary: `telemetry.js` under an
//!   unrelated directory must not be owned.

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

#[test]
fn TelemetryPathIsOwned() {
	let Owned = Exclude::Path("vs/platform/telemetry/common/telemetry.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Telemetry"));
}

#[test]
fn SubtreePrefixIsOwned() {
	let Owned = Exclude::Path("vs/platform/telemetry/browser/deep/module.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Telemetry"));
}

#[test]
fn UnrelatedPathIsNotOwned() {
	assert!(Exclude::Path("vs/editor/common/model.js").is_empty());
}

#[test]
fn EntryNameIsOwned() {
	let Owned = Exclude::Path("out/main.js");

	assert!(Owned.iter().any(|Each| Each.Identity == "Bootstrap"));
}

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
