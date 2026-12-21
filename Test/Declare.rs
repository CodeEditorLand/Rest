//! # Test::Declare: the compiled tree's `uri.d.ts` declaration emit
//!
//! ## Contract
//!
//! - `Rest::Declare::Fn(Out, PinnedSource) -> Result<usize, String>` emits the
//!   declaration closure of the pinned `vs/base/common/uri.ts` into
//!   `<Out>/vs/` with `tsrs` (in-process) and returns the count of `.d.ts`
//!   files written.
//! - The test asserts the pinned Editor source exists, the emit returns at
//!   least one declaration, `<Out>/vs/base/common/uri.d.ts` exists and
//!   declares the `URI` class (`export declare class URI`), and the scratch
//!   directory is removed afterwards.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Needs the pinned Editor source (`Dependency/Microsoft/Dependency/Editor/
//!   src/vs/base/common/uri.ts`); writes only into a scratch directory.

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

/// `tsrs` emits the `uri.d.ts` closure beside the compiled module.
#[test]
fn declare_emits_uri_dts_closure() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Source =
		Root.join("../../Dependency/Microsoft/Dependency/Editor/src");

	assert!(
		Source.join("vs/base/common/uri.ts").is_file(),
		"the pinned Editor source has vs/base/common/uri.ts"
	);

	let Out = std::env::temp_dir()
		.join(format!("rest-declare-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Out);

	let Count = Rest::Declare::Fn(&Out, &Source).expect("declares");

	assert!(Count >= 1, "at least one declaration file is emitted");

	let Uri = Out.join("vs/base/common/uri.d.ts");

	assert!(Uri.is_file(), "uri.d.ts is emitted under <Out>/vs/base/common");

	let Text = std::fs::read_to_string(&Uri).expect("uri.d.ts reads");

	assert!(
		Text.contains("export declare class URI"),
		"uri.d.ts declares the URI class"
	);

	let _ = std::fs::remove_dir_all(&Out);
}
