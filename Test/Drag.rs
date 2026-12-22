//! # Test::Drag: the `-webkit-app-region` selectors come from the tree's CSS
//!
//! ## Contract
//!
//! - Suite over `Rewrite::Drag::Extract`: collects the selector text of every
//!   style rule declaring `-webkit-app-region: drag` or `no-drag`, including
//!   rules nested in at-rules, deduplicated; ignores rules without the
//!   declaration and a sheet that does not parse.
//! - `Values` renders both lists as JSON under the two placeholder names
//!   `Rewrite::Program` substitutes.
//!
//! ## Limits
//!
//! - Uses a synthetic CSS tree in a temp directory, not the pinned tree.
//! - Asserts lightningcss's selector serialization, not the source spelling.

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

use LibraryRest::Rewrite::Drag;

/// A synthetic tree with one drag rule, one no-drag rule, a nested drag rule
/// and an unrelated rule.
const CSS:&str = concat!(
	".titlebar-drag-region { -webkit-app-region: drag; }\n",
	".menubar-menu-button { -webkit-app-region: no-drag; }\n",
	"@media (min-width: 1px) { .nested-drag { -webkit-app-region: drag; } }\n",
	".plain { color: red; }\n",
);

/// `Extract` collects the drag and no-drag selectors from the CSS tree.
#[test]
fn ExtractCollectsDragAndNoDragSelectors() {
	let Dir = tempfile::tempdir().expect("the temp directory is created");

	std::fs::write(Dir.path().join("Titlebar.css"), CSS)
		.expect("the fixture is written");

	std::fs::write(Dir.path().join("Plain.css"), ".plain { color: blue; }\n")
		.expect("the second fixture is written");

	let Selectors = Drag::Extract(Dir.path());

	assert_eq!(
		Selectors.Drag,
		vec![".titlebar-drag-region".to_string(), ".nested-drag".to_string()]
	);

	assert_eq!(Selectors.NoDrag, vec![".menubar-menu-button".to_string()]);
}

/// A sheet without the declaration yields two empty lists.
#[test]
fn ExtractIgnoresASheetWithoutTheDeclaration() {
	let Dir = tempfile::tempdir().expect("the temp directory is created");

	std::fs::write(Dir.path().join("Plain.css"), ".plain { color: blue; }\n")
		.expect("the fixture is written");

	let Selectors = Drag::Extract(Dir.path());

	assert!(Selectors.Drag.is_empty());

	assert!(Selectors.NoDrag.is_empty());
}

/// `Values` renders both lists as JSON under the two placeholder names.
#[test]
fn ValuesRenderBothListsAsJSON() {
	let Selectors = Drag::Selectors {
		Drag:vec![".a".to_string()],

		NoDrag:vec![".b".to_string()],
	};

	let Values = Drag::Values(&Selectors);

	assert_eq!(Values[0].0, Drag::Drag_Token);

	assert_eq!(Values[0].1, "[\".a\"]");

	assert_eq!(Values[1].0, Drag::No_Drag_Token);

	assert_eq!(Values[1].1, "[\".b\"]");
}
