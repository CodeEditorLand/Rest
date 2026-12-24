/// The first candidate whose source exists is the one published.
#[test]
pub fn Fn() {
	let Root = Root("First");

	let Present = Root.join("present.js");

	std::fs::write(&Present, "provider").expect("the source is written");

	let Destination = Root.join("out/Provider.js");

	match Artifact::Operation::Fn::Fn(&[
		File(&Root.join("missing.js"), &Destination, false, true),
		File(&Present, &Destination, false, true),
	]) {
		Artifact::Model::Outcome::Enum::Published(Each) => {
			assert_eq!(Each.From, Present.to_string_lossy());
		},

		Other => {
			panic!(
				"the second candidate exists and must be realised: {:?}",
				Other
			);
		},
	}

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the provider is placed"),
		"provider"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;
