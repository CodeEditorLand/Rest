//! # Test::Artifact::Inline::InlineBodyAlreadyPresentIsUnchanged: a second identical inline body reports `Unchanged` and does not move the destination mtime

/// A second identical inline body reports `Unchanged` and does not move the
/// destination mtime.
#[test]
pub fn Fn() {
	let Root = Root("InlineSame");

	let Destination = Root.join("Module.js");

	let Candidate = Artifact::Model::Candidate::ModelCandidateRow {
		Exclude: vec![],

		Force: true,

		From: "data:text/javascript,export const A = 1;\n".to_string(),

		Recursive: false,

		To: Destination.to_string_lossy().to_string(),
	};

	Artifact::Operation::Fn::Fn(&[Candidate.clone()]);

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	Unchanged(Artifact::Operation::Fn::Fn(&[Candidate]));

	assert_eq!(
		Before,
		std::fs::metadata(&Destination)
			.expect("the destination exists")
			.modified()
			.expect("the destination has a time"),
		"an identical inline body must not be rewritten"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::{
	Conflict::Fn as Conflict,
	File::Fn as File,
	Published::Fn as Published,
	Root::Fn as Root,
	Unchanged::Fn as Unchanged,
};
