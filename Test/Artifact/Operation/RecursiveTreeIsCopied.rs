//! # Test::Artifact::Operation::RecursiveTreeIsCopied: a recursive candidate copies nested files to the destination tree

/// A recursive candidate copies nested files to the destination tree.
#[test]
pub fn Fn() {
	let Root = Root("Tree");

	let Source = Root.join("source");

	let Destination = Root.join("out");

	std::fs::create_dir_all(Source.join("inner")).expect("the tree is created");

	std::fs::write(Source.join("Top.js"), "top").expect("the file is written");

	std::fs::write(Source.join("inner/Deep.js"), "deep")
		.expect("the nested file is written");

	Published(Artifact::Operation::Fn::Fn(&[File(
		&Source,
		&Destination,
		true,
		true,
	)]));

	assert_eq!(
		std::fs::read_to_string(Destination.join("Top.js"))
			.expect("top is copied"),
		"top"
	);

	assert_eq!(
		std::fs::read_to_string(Destination.join("inner/Deep.js"))
			.expect("deep is copied"),
		"deep"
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
