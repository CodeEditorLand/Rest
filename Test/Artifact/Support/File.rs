//! # Test::Artifact::Support::File: a candidate pointing at a file

/// A candidate pointing at a file.
pub fn Fn(
	From: &Path,

	To: &Path,

	Recursive: bool,

	Force: bool,
) -> Artifact::Model::Candidate::ModelCandidateRow {
	Artifact::Model::Candidate::ModelCandidateRow {
		Exclude: vec![],

		Force,

		From: From.to_string_lossy().to_string(),

		Recursive,

		To: To.to_string_lossy().to_string(),
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::{
	Conflict::Fn as Conflict,
	Published::Fn as Published,
	Root::Fn as Root,
	Unchanged::Fn as Unchanged,
};
