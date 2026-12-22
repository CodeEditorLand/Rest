//! # Test::Server: what the build's swap must preserve
//!
//! ## Contract
//!
//! - Suite over `LibraryRest::Server::Staging::Swap(<Final>, <Staging>,
//!   <Previous>)`, `Staging::Recover(<Final>, <Previous>)` and
//!   `LibraryRest::Server::Map::Fn`: a successful swap replaces the tree and
//!   removes the previous one, a first swap into an absent tree succeeds, an
//!   interrupted swap keeps the previous tree and recovers, and a rewritten
//!   module loses its map and comment.
//! - `MUST` make `Recover` a no-op when the final tree exists, so a live tree
//!   is never overwritten by an old one (mechanism: `Staging::Recover`).
//! - `MUST` leave no staging or previous directory after a swap (mechanism:
//!   `assert!` on `exists()`).
//!
//! ## Limits
//!
//! - Does not exercise the store record or `Build::Fn`; only the staging
//!   renames and the map removal.
//! - Uses a per-process directory under `std::env::temp_dir()`, not
//!   `CARGO_TARGET_TMPDIR`.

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

use std::path::{Path, PathBuf};

/// A scratch directory removed when the test ends.
struct Fixture {
	/// The scratch directory this fixture owns.
	Root:PathBuf,
}

impl Fixture {
	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("rest-server-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("root");

		Self { Root }
	}

	/// A path inside the scratch directory, as a display string.
	fn At(&self, Name:&str) -> String {
		self.Root.join(Name).display().to_string()
	}
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// Write one file, creating its parent directories.
fn Write(At:&Path, Body:&str) {
	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).expect("parent");
		},

		None => {},
	}

	std::fs::write(At, Body).expect("write");
}

/// A swap moves the staging tree into the final path and removes the previous
/// one.
#[test]
fn a_successful_swap_replaces_the_tree_and_removes_the_previous_one() {
	let Fixture = Fixture::New("swap");

	let Final = Fixture.At("tree");

	let Staging = Fixture.At("tree.staging");

	let Previous = Fixture.At("tree.previous");

	Write(&Path::new(&Final).join("old.txt"), "old");

	Write(&Path::new(&Staging).join("new.txt"), "new");

	LibraryRest::Server::Staging::Swap(&Final, &Staging, &Previous)
		.expect("swaps");

	assert!(Path::new(&Final).join("new.txt").exists());

	assert!(!Path::new(&Final).join("old.txt").exists());

	assert!(!Path::new(&Staging).exists());

	assert!(!Path::new(&Previous).exists());
}

/// A swap into an absent final tree succeeds.
#[test]
fn a_first_swap_into_an_absent_tree_succeeds() {
	let Fixture = Fixture::New("first");

	let Final = Fixture.At("tree");

	let Staging = Fixture.At("tree.staging");

	let Previous = Fixture.At("tree.previous");

	Write(&Path::new(&Staging).join("new.txt"), "new");

	LibraryRest::Server::Staging::Swap(&Final, &Staging, &Previous)
		.expect("swaps");

	assert!(Path::new(&Final).join("new.txt").exists());

	assert!(!Path::new(&Staging).exists());
}

/// `Recover` restores the previous tree when the final tree is absent, and is
/// a no-op when it exists.
#[test]
fn an_interrupted_swap_keeps_the_previous_tree_and_recovers() {
	let Fixture = Fixture::New("recover");

	let Final = Fixture.At("tree");

	let Previous = Fixture.At("tree.previous");

	// The state a kill between the two renames leaves: the previous tree is
	// under `Previous` and `Final` does not exist.
	Write(&Path::new(&Previous).join("prev.txt"), "prev");

	LibraryRest::Server::Staging::Recover(&Final, &Previous).expect("recovers");

	assert!(Path::new(&Final).join("prev.txt").exists());

	assert!(!Path::new(&Previous).exists());

	// Calling it again is a no-op: a live tree is never overwritten by an old
	// one.
	Write(&Path::new(&Final).join("live.txt"), "live");

	LibraryRest::Server::Staging::Recover(&Final, &Previous).expect("no-op");

	assert!(Path::new(&Final).join("live.txt").exists());
}

/// `Map::Fn` removes the sibling map and the source-map comment, returning the
/// number of maps removed.
#[test]
fn a_rewritten_module_loses_its_map_and_comment() {
	let Fixture = Fixture::New("maps");

	let Module = Fixture.At("out/module.js");

	Write(
		&Path::new(&Module),
		"export const A = 1;\n//# sourceMappingURL=module.js.map\n",
	);

	Write(&Path::new(&format!("{}.map", Module)), "{\"version\":3}");

	assert_eq!(
		LibraryRest::Server::Map::Fn(&[PathBuf::from(&Module)])
			.expect("maps dropped"),
		1
	);

	assert!(!Path::new(&format!("{}.map", Module)).exists());

	let Text = std::fs::read_to_string(&Module).expect("module");

	assert!(!Text.contains("sourceMappingURL"));

	assert!(Text.contains("export const A = 1;"));
}
