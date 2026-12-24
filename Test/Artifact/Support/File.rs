/// A candidate pointing at a file.
pub fn Fn(
	From:&Path,

	To:&Path,

	Recursive:bool,

	Force:bool,
) -> Artifact::Model::Candidate::Struct {
	Artifact::Model::Candidate::Struct {
		Exclude:vec![],

		Force,

		From:From.to_string_lossy().to_string(),

		Recursive,

		To:To.to_string_lossy().to_string(),
	}
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;
