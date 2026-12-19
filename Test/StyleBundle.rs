//! # Test::StyleBundle: imports are followed and deduplicated
//!
//! ## What this is
//!
//! Writes three stylesheets to a temporary directory - an entry that imports
//! two parts, one of which is imported twice - bundles them, and asserts the
//! result contains each part exactly once.
//!
//! ## Why it exists
//!
//! A bundler that only concatenated would duplicate the shared part, and one
//! that dropped imports would produce a sheet with fewer rules than the source.
//! Both are invisible to a test that merely checks for output, so the assertion
//! counts occurrences rather than looking for presence.
//!
//! ## What it refuses
//!
//! - A guessed path: the fixtures are written to a fresh temporary directory
//!   and removed afterwards, so the test does not depend on the working tree.
//! - A silent failure: a bundle or print error fails the test with its message.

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

/// Write the fixtures and return the entry path.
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
