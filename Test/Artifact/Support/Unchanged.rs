use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Conflict::Fn as Conflict;

/// Assert that an outcome is unchanged.
pub fn Fn(Each:Artifact::Model::Outcome::Enum) {
	match Each {
		Artifact::Model::Outcome::Enum::Unchanged(_) => {},

		Other => {
			panic!("expected an unchanged destination, got {:?}", Other);
		},
	}
}
