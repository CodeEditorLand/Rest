use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;

/// A source whose bytes changed is published over the destination.
#[test]
pub fn Fn() {
	let Root = Root("Changed");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	Artifact::Operation::Fn::Fn(&[File(&Source, &Destination, false, true)]);

	std::fs::write(&Source, "body and more").expect("the source is rewritten");

	Published(Artifact::Operation::Fn::Fn(&[File(&Source, &Destination, false, true)]));

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"body and more"
	);
}
