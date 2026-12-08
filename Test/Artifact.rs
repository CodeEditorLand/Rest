//! # Test::Artifact: a provider lands where the contract names it
//!
//! ## What this is
//!
//! The placement mechanism of `Artifact::Fn`: inline bodies, ordered
//! candidates, incremental trees and the freshness rule.
//!
//! ## Why it exists
//!
//! A copy that rewrites every file on every build is invisible in a test that
//! only checks the destination exists - it is a build that takes minutes and
//! an FSEvents storm. `FreshDestinationIsNotRewritten` asserts the mtime did
//! not move, which is the only observable difference between "copied" and
//! "left alone".
//!
//! ## What it refuses
//!
//! - A shared fixture directory: each test owns a directory under
//!   `CARGO_TARGET_TMPDIR` and clears it first, so a stale file from an earlier
//!   run cannot make a freshness test pass.
//! - An assertion on `Resolved` alone: the bytes on disk are read back.

use std::path::{Path, PathBuf};

use Library::Artifact;

/// A directory this test owns, empty on entry.
fn Root(Name:&str) -> PathBuf {
	let Path =
		Path::new(env!("CARGO_TARGET_TMPDIR")).join("Artifact").join(Name);

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("the fixture root is creatable");

	Path
}

/// A candidate pointing at a file.
fn File(
	From:&Path,
	To:&Path,
	Recursive:bool,
	Force:bool,
) -> Artifact::Candidate {
	Artifact::Candidate {
		From:From.to_string_lossy().to_string(),

		To:To.to_string_lossy().to_string(),

		Recursive,

		Force,
	}
}

#[test]
fn InlineBodyIsWritten() {
	let Root = Root("Inline");

	let Destination = Root.join("nested/deeper/Module.js");

	let Outcome = Artifact::Fn(&[Artifact::Candidate {
		From:"data:text/javascript,export const A = 1;\n".to_string(),

		To:Destination.to_string_lossy().to_string(),

		Recursive:false,

		Force:true,
	}]);

	assert!(Outcome.Resolved.is_some());

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the body is written"),
		"export const A = 1;\n"
	);
}

#[test]
fn FirstExistingCandidateWins() {
	let Root = Root("First");

	let Missing = Root.join("missing.js");

	let Present = Root.join("present.js");

	std::fs::write(&Present, "provider").expect("the source is written");

	let Destination = Root.join("out/Provider.js");

	let Outcome = Artifact::Fn(&[
		File(&Missing, &Destination, false, true),
		File(&Present, &Destination, false, true),
	]);

	match Outcome.Resolved {
		Some(Each) => {
			assert_eq!(Each.From, Present.to_string_lossy());
		},

		None => {
			panic!("the second candidate exists and must be realised");
		},
	}

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the provider is placed"),
		"provider"
	);
}

#[test]
fn MissingSourcesResolveToNothing() {
	let Root = Root("Missing");

	let Outcome = Artifact::Fn(&[File(
		&Root.join("absent.js"),
		&Root.join("out/Module.js"),
		false,
		true,
	)]);

	assert_eq!(Outcome.Resolved, None);

	assert_eq!(Outcome.Error, None);
}

#[test]
fn FreshDestinationIsNotRewritten() {
	let Root = Root("Fresh");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	let First = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	assert!(First.Resolved.is_some());

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	let Second = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	assert!(Second.Resolved.is_some());

	let After = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	assert_eq!(Before, After, "a fresh destination must not be rewritten");
}

#[test]
fn ChangedSizeIsCopied() {
	let Root = Root("Changed");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	std::fs::write(&Source, "body and more").expect("the source is rewritten");

	let Outcome = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	assert!(Outcome.Resolved.is_some());

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"body and more"
	);
}

#[test]
fn RecursiveTreeIsCopied() {
	let Root = Root("Tree");

	let Source = Root.join("source");

	let Destination = Root.join("out");

	std::fs::create_dir_all(Source.join("inner")).expect("the tree is created");

	std::fs::write(Source.join("Top.js"), "top").expect("the file is written");

	std::fs::write(Source.join("inner/Deep.js"), "deep")
		.expect("the nested file is written");

	let Outcome = Artifact::Fn(&[File(&Source, &Destination, true, true)]);

	assert!(Outcome.Resolved.is_some());

	assert_eq!(
		std::fs::read_to_string(Destination.join("Top.js"))
			.expect("top is copied"),
		"top"
	);

	assert_eq!(
		std::fs::read_to_string(Destination.join("inner/Deep.js"))
			.expect("deep is copied"),
		"deep"
	);
}

#[test]
fn ForceFalseLeavesDifferingDestination() {
	let Root = Root("Force");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "provider").expect("the source is written");

	std::fs::create_dir_all(Root.join("out"))
		.expect("the directory is created");

	std::fs::write(&Destination, "already here")
		.expect("the destination is written");

	let Outcome = Artifact::Fn(&[File(&Source, &Destination, false, false)]);

	assert!(Outcome.Resolved.is_some());

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"already here",
		"a candidate that may not overwrite must leave the destination alone"
	);
}
