//! # Test::Artifact::Support::Published: assert that an outcome is a publication

/// Assert that an outcome is a publication.
pub fn Fn(Each: Artifact::Model::Outcome::ModelOutcomeEnum) {
	match Each {
		Artifact::Model::Outcome::ModelOutcomeEnum::Published(_) => {},

		Other => {
			panic!("expected a publication, got {:?}", Other);
		},
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::{
	Conflict::Fn as Conflict,
	File::Fn as File,
	Root::Fn as Root,
	Unchanged::Fn as Unchanged,
};
