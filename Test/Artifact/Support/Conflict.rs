/// Assert that an outcome is a conflict.
pub fn Fn(Each:Artifact::Model::Outcome::Enum) {
	match Each {
		Artifact::Model::Outcome::Enum::Conflict(_) => {},

		Other => {
			panic!("expected a conflict, got {:?}", Other);
		},
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
