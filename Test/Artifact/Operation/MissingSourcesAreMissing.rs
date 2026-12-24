use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;

/// A candidate whose source does not exist reports `Missing`.
#[test]
pub fn Fn() {
	let Root = Root("Missing");

	let Outcome = Artifact::Operation::Fn::Fn(&[File(
		&Root.join("absent.js"),
		&Root.join("out/Module.js"),
		false,
		true,
	)]);

	assert_eq!(Outcome, Artifact::Model::Outcome::Enum::Missing);
}
