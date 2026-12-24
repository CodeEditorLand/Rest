use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;

/// Assert that an outcome is a publication.
pub fn Fn(Each:Artifact::Model::Outcome::Enum) {
	match Each {
		Artifact::Model::Outcome::Enum::Published(_) => {},

		Other => {
			panic!("expected a publication, got {:?}", Other);
		},
	}
}
