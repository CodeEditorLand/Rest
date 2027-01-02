//! # Test::Artifact::Operation::MissingSourcesAreMissing: a candidate whose source does not exist reports `Missing`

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

	assert_eq!(Outcome, Artifact::Model::Outcome::ModelOutcomeEnum::Missing);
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
