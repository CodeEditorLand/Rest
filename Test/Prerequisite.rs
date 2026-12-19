//! # Test::Prerequisite: the generated registry matches the committed one
//!
//! ## Contract
//!
//! - Suite over `Prerequisite::Proposal::Fn(<Directory>, "\n")`: regenerates
//!   `extensionsApiProposals.ts` from the vendored editor's proposal
//!   declarations and compares it with the committed file.
//! - `MUST` normalise CRLF in the committed file before comparing, so a
//!   line-ending difference is not a content difference (mechanism:
//!   `replace("\r\n", "\n")`).
//! - `MUST` fail when the declarations directory is absent rather than read it
//!   as an empty registry (mechanism: `assert!` on `Directory.is_dir()`).
//!
//! ## Limits
//!
//! - Depends on the vendored tree at
//!   `../../Dependency/Microsoft/Dependency/Editor`.
//! - Compares one generated file only; other prerequisite outputs are not
//!   checked.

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

use Rest::Prerequisite::Proposal;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

/// The regenerated registry matches the committed file byte for byte after
/// line-ending normalisation.
#[test]
fn RegeneratesTheCommittedRegistry() {
	let Root = Upstream();

	let Directory = Root.join(Proposal::Source::Const);

	assert!(
		Directory.is_dir(),
		"the declarations directory is present: {}",
		Directory.display()
	);

	let Generated =
		Proposal::Fn(&Directory, "\n").expect("the registry is generated");

	let Committed =
		std::fs::read_to_string(Root.join(Proposal::Destination::Const))
			.expect("the committed registry is readable");

	assert_eq!(
		Committed.replace("\r\n", "\n"),
		Generated,
		"the regenerated registry matches the committed one byte for byte"
	);
}
