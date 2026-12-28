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

use crate::Support::{
	File::Fn as File,
	Published::Fn as Published,
	Root::Fn as Root,
	Unchanged::Fn as Unchanged,
};
