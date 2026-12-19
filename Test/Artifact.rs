//! # Test::Artifact: a provider lands where the contract names it
//!
//! ## Contract
//!
//! - Suite over `Artifact::Fn(&[Candidate]) -> Outcome`: an inline data-URI
//!   body is written, an identical inline body leaves the destination mtime
//!   unchanged, the first existing candidate wins, missing sources report
//!   `Missing`, a fresh destination is `Unchanged`, changed bytes are
//!   `Published`, a recursive tree is copied, and a differing destination with
//!   `Force` false reports `Conflict` and keeps its bytes.
//! - `MUST NOT` share a fixture directory: each test owns and clears
//!   `CARGO_TARGET_TMPDIR/Artifact/<Name>` (mechanism: `Root`).
//! - `MUST NOT` assert on the outcome alone: the bytes on disk and the mtime
//!   are read back (mechanism: `std::fs::read_to_string` and `metadata`).
//!
//! ## Limits
//!
//! - Does not exercise `Outcome::Refused` or non-empty `Candidate::Exclude`
//!   patterns; `Exclude` owns pattern matching.
//! - Freshness is observed through the destination mtime, not through a
//!   filesystem watch.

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

use Rest::Artifact;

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
		Exclude:vec![],

		Force,

		From:From.to_string_lossy().to_string(),

		Recursive,

		To:To.to_string_lossy().to_string(),
	}
}

/// Assert that an outcome is a publication.
fn Published(Each:Artifact::Outcome) {
	match Each {
		Artifact::Outcome::Published(_) => {},

		Other => {
			panic!("expected a publication, got {:?}", Other);
		},
	}
}

/// Assert that an outcome is unchanged.
fn Unchanged(Each:Artifact::Outcome) {
	match Each {
		Artifact::Outcome::Unchanged(_) => {},

		Other => {
			panic!("expected an unchanged destination, got {:?}", Other);
		},
	}
}

/// Assert that an outcome is a conflict.
fn Conflict(Each:Artifact::Outcome) {
	match Each {
		Artifact::Outcome::Conflict(_) => {},

		Other => {
			panic!("expected a conflict, got {:?}", Other);
		},
	}
}

/// An inline `data:` body is written to the destination path.
#[test]
fn InlineBodyIsWritten() {
	let Root = Root("Inline");

	let Destination = Root.join("nested/deeper/Module.js");

	let Outcome = Artifact::Fn(&[Artifact::Candidate {
		Exclude:vec![],

		Force:true,

		From:"data:text/javascript,export const A = 1;\n".to_string(),

		Recursive:false,

		To:Destination.to_string_lossy().to_string(),
	}]);

	Published(Outcome);

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the body is written"),
		"export const A = 1;\n"
	);
}

/// A second identical inline body reports `Unchanged` and does not move the
/// destination mtime.
#[test]
fn InlineBodyAlreadyPresentIsUnchanged() {
	let Root = Root("InlineSame");

	let Destination = Root.join("Module.js");

	let Candidate = Artifact::Candidate {
		Exclude:vec![],

		Force:true,

		From:"data:text/javascript,export const A = 1;\n".to_string(),

		Recursive:false,

		To:Destination.to_string_lossy().to_string(),
	};

	Artifact::Fn(&[Candidate.clone()]);

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	let Second = Artifact::Fn(&[Candidate]);

	Unchanged(Second);

	let After = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	assert_eq!(Before, After, "an identical inline body must not be rewritten");
}

/// The first candidate whose source exists is the one published.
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

	match Outcome {
		Artifact::Outcome::Published(Each) => {
			assert_eq!(Each.From, Present.to_string_lossy());
		},

		Other => {
			panic!(
				"the second candidate exists and must be realised: {:?}",
				Other
			);
		},
	}

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the provider is placed"),
		"provider"
	);
}

/// A candidate whose source does not exist reports `Missing`.
#[test]
fn MissingSourcesAreMissing() {
	let Root = Root("Missing");

	let Outcome = Artifact::Fn(&[File(
		&Root.join("absent.js"),
		&Root.join("out/Module.js"),
		false,
		true,
	)]);

	assert_eq!(Outcome, Artifact::Outcome::Missing);
}

/// Re-publishing identical bytes reports `Unchanged` and leaves the mtime
/// alone.
#[test]
fn FreshDestinationIsUnchanged() {
	let Root = Root("Fresh");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	let First = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	Published(First);

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	let Second = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	Unchanged(Second);

	let After = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	assert_eq!(Before, After, "a fresh destination must not be rewritten");
}

/// A source whose bytes changed is published over the destination.
#[test]
fn ChangedSizeIsPublished() {
	let Root = Root("Changed");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	std::fs::write(&Source, "body and more").expect("the source is rewritten");

	let Outcome = Artifact::Fn(&[File(&Source, &Destination, false, true)]);

	Published(Outcome);

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"body and more"
	);
}

/// A recursive candidate copies nested files to the destination tree.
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

	Published(Outcome);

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

/// A differing destination with `Force` false reports `Conflict` and keeps
/// its bytes.
#[test]
fn ForceFalseIsAConflict() {
	let Root = Root("Force");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "provider").expect("the source is written");

	std::fs::create_dir_all(Root.join("out"))
		.expect("the directory is created");

	std::fs::write(&Destination, "already here")
		.expect("the destination is written");

	let Outcome = Artifact::Fn(&[File(&Source, &Destination, false, false)]);

	Conflict(Outcome);

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"already here"
	);
}
