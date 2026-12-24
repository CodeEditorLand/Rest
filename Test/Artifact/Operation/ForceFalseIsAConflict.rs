/// A differing destination with `Force` false reports `Conflict` and keeps
/// its bytes.
#[test]
pub fn Fn() {
	let Root = Root("Force");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "provider").expect("the source is written");

	std::fs::create_dir_all(Root.join("out"))
		.expect("the directory is created");

	std::fs::write(&Destination, "already here")
		.expect("the destination is written");

	Conflict(Artifact::Operation::Fn::Fn(&[File(&Source, &Destination, false, false)]));

	assert_eq!(
		std::fs::read_to_string(&Destination).expect("the destination is read"),
		"already here"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;
