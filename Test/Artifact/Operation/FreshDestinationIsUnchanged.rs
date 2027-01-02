//! # Test::Artifact::Operation::FreshDestinationIsUnchanged: re-publishing identical bytes reports `Unchanged` and leaves the mtime alone

/// Re-publishing identical bytes reports `Unchanged` and leaves the mtime
/// alone.
#[test]
pub fn Fn() {
	let Root = Root("Fresh");

	let Source = Root.join("source.js");

	let Destination = Root.join("out/Module.js");

	std::fs::write(&Source, "body").expect("the source is written");

	Published(Artifact::Operation::Fn::Fn(&[File(
		&Source,
		&Destination,
		false,
		true,
	)]));

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	Unchanged(Artifact::Operation::Fn::Fn(&[File(
		&Source,
		&Destination,
		false,
		true,
	)]));

	assert_eq!(
		Before,
		std::fs::metadata(&Destination)
			.expect("the destination exists")
			.modified()
			.expect("the destination has a time"),
		"a fresh destination must not be rewritten"
	);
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
