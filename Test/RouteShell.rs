//! # Test::RouteShell: Sky's shell table reflected with origins
//!
//! ## Contract
//!
//! - `Fact::RouteShell::Fn(<RouteShell.ts>)` reflects every `ShellTable` row
//!   into `Common::RouteShell::Row` with `Variant`, `Page`, `RouteID`,
//!   `Routes`, `Boot`, `PackName`, `Desktop` and `Origin`
//!   (`Element/Sky/Source/Shell/RouteShell.ts:<line>`).
//! - `MUST` keep the representative Wind route ids: `Browser -> R1`, `Mountain
//!   -> R3`, `Node -> R33`.
//! - `MUST` carry an origin on every row.
//!
//! ## Limits
//!
//! - Reads the authored Sky and Wind source files only; asserts representative
//!   rows, not the full table.
//!
//! Because: the shell table is the one Sky declaration Rest needs, and it lies
//! outside Rest's pinned VS Code source scan.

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

use Rest::Fact::RouteShell;

/// Reflect Sky's `ShellTable` and assert its representative rows.
#[test]
fn UpstreamShellTableIsReflected() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Sky/Source/Shell/RouteShell.ts");

	let Rows = RouteShell::Fn(&Path).expect("the Sky shell table is reflected");

	assert!(Rows.len() >= 10, "the whole table is reflected: {}", Rows.len());

	assert!(
		Rows.iter().all(|Each| !Each.Origin.is_empty()),
		"every row carries its upstream origin"
	);

	assert!(
		Rows.iter().all(|Each| {
			Each.Origin.starts_with("Element/Sky/Source/Shell/RouteShell.ts:")
		}),
		"every origin names the Sky shell table file"
	);

	let Browser = Rows
		.iter()
		.find(|Each| Each.Variant == "Browser")
		.expect("the Browser row is reflected");

	assert_eq!(Browser.RouteID, "R1");

	assert_eq!(Browser.Page, "/Browser");

	assert_eq!(Browser.Desktop, "browser");

	assert!(Browser.Routes.iter().any(|Each| Each == "R1"));

	let Mountain = Rows
		.iter()
		.find(|Each| Each.Variant == "Mountain")
		.expect("the Mountain row is reflected");

	assert_eq!(Mountain.RouteID, "R3");

	assert_eq!(Mountain.Desktop, "desktop");

	let Node = Rows
		.iter()
		.find(|Each| Each.Variant == "Node")
		.expect("the Node row is reflected");

	assert_eq!(Node.RouteID, "R33");

	let Bundled = Rows
		.iter()
		.find(|Each| Each.Variant == "Bundled/Browser")
		.expect("the Bundled/Browser row is reflected");

	assert!(Bundled.Boot);

	assert_eq!(Bundled.PackName, "browser");
}
