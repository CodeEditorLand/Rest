//! # Test::Artifact::Inline::InlineBodyIsWritten: an inline `data:` body is written to the destination path

/// An inline `data:` body is written to the destination path.
#[test]
pub fn Fn() {
	let Root = Root("Inline");

	let Destination = Root.join("nested/deeper/Module.js");

	Published(Artifact::Operation::Fn::Fn(&[
		Artifact::Model::Candidate::ModelCandidateRow {
			Exclude: vec![],

			Force: true,

			From: "data:text/javascript,export const A = 1;\n".to_string(),

			Recursive: false,

			To: Destination.to_string_lossy().to_string(),
		},
	]));

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the body is written"),
		"export const A = 1;\n"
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
