//! # Test::Explore: the generated exploration arms and the committed projection
//!
//! ## Contract
//!
//! - Suite over `Reach::Explore::Is_Builtin`, `Context_Of` and `Topic_Seed`:
//!   the macro-generated arms classify the named builtins, contexts and topics,
//!   and `Topics` holds eleven entries.
//! - Suite over `Reach::Explore::Fn(&Layout::Default::Fn(), <Entries>)`: the
//!   exploration runs over the pinned source with the product's entry set and
//!   returns `Ok` without rewriting the committed projection.
//! - Suite over `Reach::Explore::Render`: the rendered exploration equals the
//!   committed `Explore.md` (mechanism: `Store::Model::Gate`).
//! - Refuses a guess: every assertion is a named classification or the `Ok` of
//!   the real walk (mechanism: `assert` / `expect`).
//!
//! ## Limits
//!
//! - Depends on the pinned source tree and the committed `Explore.md`; either
//!   changing makes the suite fail until re-rendered.
//! - Asserts selected arms and topics, not every generated arm.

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

use Rest::Reach::Explore;

/// The generated arms classify builtins, contexts and topics, and `Topics`
/// has eleven entries.
#[test]
fn the_generated_match_arms_classify_builtins_contexts_and_topics() {
	assert!(Explore::Is_Builtin("fs"));

	assert!(Explore::Is_Builtin("child_process"));

	assert!(!Explore::Is_Builtin("vscode"));

	assert!(!Explore::Is_Builtin("vs/base/common/lifecycle"));

	assert_eq!(
		Explore::Context_Of("platform/agentHost/node/agentHostMain.ts"),
		"node"
	);

	assert_eq!(
		Explore::Context_Of("code/electron-main/main.ts"),
		"electron-main"
	);

	assert_eq!(
		Explore::Context_Of("workbench/contrib/foo/browser/x.ts"),
		"browser/common"
	);

	assert_eq!(
		Explore::Topic_Seed("agent host"),
		Some("platform/agentHost/node/agentHostMain.ts")
	);

	assert_eq!(
		Explore::Topic_Seed("extension host"),
		Some("workbench/api/node/extensionHostProcess.ts")
	);

	assert_eq!(Explore::Topic_Seed("bogus"), None);

	assert_eq!(Explore::Topics.len(), 11);
}

/// `Explore::Fn` runs over the default layout and the product's entry set
/// without refusing, and leaves the committed projection unchanged.
#[test]
fn the_exploration_runs_over_the_default_layout() {
	let Layout = Rest::Layout::Default::Fn();

	let Entries = Rest::Server::Product()
		.Entries()
		.expect("the product declares an entry set");

	Explore::Fn(&Layout, Entries)
		.expect("the exploration runs over the pinned source");
}

/// The rendered exploration matches the committed `Explore.md`.
#[test]
fn the_committed_explore_projection_is_current() {
	let Layout = Rest::Layout::Default::Fn();

	let Entries = Rest::Server::Product()
		.Entries()
		.expect("the product declares an entry set");

	let Text =
		Explore::Render(&Layout, Entries).expect("renders the exploration");

	let ElementDir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	Store::Model::Gate(ElementDir, "Explore.md", &Text)
		.expect("the committed projection is current");
}
