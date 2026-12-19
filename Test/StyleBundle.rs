//! # Test::StyleBundle: imports are followed and deduplicated
//!
//! ## Contract
//!
//! - `FollowsImportsAndEmitsEachPartOnce`: `Bundle::Fn(<Entry>, false,
//!   <Targets>)` over a fixture tree with a shared sheet imported directly and
//!   through a part yields `Ok` code containing `.Shared` exactly once and both
//!   `.Part` and `.Entry`.
//! - `MUST` count occurrences rather than check presence, so a duplicated
//!   shared sheet fails the assertion (mechanism:
//!   `matches(".Shared").count()`).
//! - Refuses a fixture in the working tree: the fixtures are written under
//!   `temp_dir()/rest-style-bundle-<pid>` and removed at the end (mechanism:
//!   `std::env::temp_dir` and `remove_dir_all`).
//! - Refuses a silent bundle failure: a `Bundle::Fn` error fails the test with
//!   its message (mechanism: `expect`).
//!
//! ## Limits
//!
//! - Removes the fixture directory only on the success path; a panicking
//!   assertion leaves it under the system temporary directory.
//! - Tests one `@import` graph with `Minify` false and `Targets::default()`;
//!   missing imports, minification and target options are not exercised.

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

use lightningcss::targets::Targets;
use Rest::Style::Bundle;

/// Write the fixtures and return the entry path and the fixture root.
fn Fixtures() -> (PathBuf, PathBuf) {
	let Root = std::env::temp_dir()
		.join(format!("rest-style-bundle-{}", std::process::id()));

	std::fs::create_dir_all(&Root).expect("the fixture directory is created");

	std::fs::write(Root.join("shared.css"), ".Shared { color: green; }\n")
		.expect("shared fixture is written");

	std::fs::write(
		Root.join("part.css"),
		"@import \"./shared.css\";\n.Part { color: blue; }\n",
	)
	.expect("part fixture is written");

	let Entry = Root.join("entry.css");

	std::fs::write(
		&Entry,
		"@import \"./shared.css\";\n@import \"./part.css\";\n.Entry { color: \
		 red; }\n",
	)
	.expect("entry fixture is written");

	(Entry, Root)
}

/// The shared sheet is emitted once and every part is present.
#[test]
fn FollowsImportsAndEmitsEachPartOnce() {
	let (Entry, Root) = Fixtures();

	let Compiled = Bundle::Fn(&Entry, false, Targets::default())
		.expect("the bundle compiles");

	let Count = Compiled.Code.matches(".Shared").count();

	assert_eq!(
		Count, 1,
		"the shared part is emitted once, not twice: {}",
		Compiled.Code
	);

	assert!(
		Compiled.Code.contains(".Part") && Compiled.Code.contains(".Entry"),
		"every part is present: {}",
		Compiled.Code
	);

	std::fs::remove_dir_all(&Root).ok();
}
