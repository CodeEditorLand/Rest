//! # Test::Artifact::Support::Unchanged: assert that an outcome is unchanged

/// Assert that an outcome is unchanged.
pub fn Fn(Each: Artifact::Model::Outcome::ModelOutcomeEnum) {
	match Each {
		Artifact::Model::Outcome::ModelOutcomeEnum::Unchanged(_) => {},

		Other => {
			panic!("expected an unchanged destination, got {:?}", Other);
		},
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::{
	Conflict::Fn as Conflict,
	File::Fn as File,
	Published::Fn as Published,
	Root::Fn as Root,
};
