//! # Test::Prerequisite: the generated registry matches the committed one
//!
//! ## What this is
//!
//! Regenerates `extensionsApiProposals.ts` from the vendored editor's
//! declarations and compares it with the file Microsoft committed.
//!
//! ## Why it exists
//!
//! A generator that only "produces something" proves nothing. Upstream commits
//! the output of its own generator, so that file is ground truth: if Rest's
//! bytes match it, Rest reproduces the prerequisite; if they differ, the
//! difference names exactly what is wrong.
//!
//! ## What it refuses
//!
//! - A line-ending difference mistaken for a content difference: the committed
//!   file may carry CRLF, so both sides are normalised before comparing.
//! - A missing input read as an empty registry: a missing directory fails the
//!   test rather than producing an empty file.

use std::path::PathBuf;

use Library::Prerequisite::Proposal;

/// The vendored upstream repository this crate compiles.
fn Upstream() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor")
}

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
