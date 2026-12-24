use std::path::{Path, PathBuf};

use LibraryRest::Artifact;

use crate::Support::Root::Fn as Root;
use crate::Support::File::Fn as File;
use crate::Support::Published::Fn as Published;
use crate::Support::Unchanged::Fn as Unchanged;
use crate::Support::Conflict::Fn as Conflict;

/// A second identical inline body reports `Unchanged` and does not move the
/// destination mtime.
#[test]
pub fn Fn() {
	let Root = Root("InlineSame");

	let Destination = Root.join("Module.js");

	let Candidate = Artifact::Model::Candidate::Struct {
		Exclude:vec![],

		Force:true,

		From:"data:text/javascript,export const A = 1;\n".to_string(),

		Recursive:false,

		To:Destination.to_string_lossy().to_string(),
	};

	Artifact::Operation::Fn::Fn(&[Candidate.clone()]);

	let Before = std::fs::metadata(&Destination)
		.expect("the destination exists")
		.modified()
		.expect("the destination has a time");

	Unchanged(Artifact::Operation::Fn::Fn(&[Candidate]));

	assert_eq!(
		Before,
		std::fs::metadata(&Destination)
			.expect("the destination exists")
			.modified()
			.expect("the destination has a time"),
		"an identical inline body must not be rewritten"
	);
}
