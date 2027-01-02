//! # Test::Prerequisite::RegeneratesTheCommittedRegistry: the regenerated registry matches the committed file byte for byte after line-ending normalisation

/// The regenerated registry matches the committed file byte for byte after
/// line-ending normalisation.
#[test]
pub fn Fn() {
	let Root = Upstream();

	let Directory = Root.join(Proposal::Source::Const);

	assert!(
		Directory.is_dir(),
		"the declarations directory is present: {}",
		Directory.display()
	);

	assert_eq!(
		std::fs::read_to_string(Root.join(Proposal::Destination::Const))
			.expect("the committed registry is readable")
			.replace("\r\n", "\n"),
		Proposal::Fn::Fn(&Directory, "\n").expect("the registry is generated"),
		"the regenerated registry matches the committed one byte for byte"
	);
}

use std::path::PathBuf;

use LibraryRest::Prerequisite::Proposal;

use crate::Support::Upstream::Fn as Upstream;
