//! # Test::ExtensionPoint::ExtractsTheCommittedNames: the extracted extension-point names equal the committed registry and resolve every descriptor

/// The extracted extension-point names equal the committed registry and
/// resolve every descriptor.
#[test]
pub fn Fn() {
	let Root = Upstream();

	let Found = ExtensionPoint::Read::Fn::Fn(&Root.join("src/vs"))
		.expect("the tree is walked");

	let Committed = std::fs::read_to_string(Root.join(
		"src/vs/workbench/services/extensions/common/extensionPoints.json",
	))
	.expect("the committed registry is readable");

	// The committed file is a JSON array of strings; its members are the
	// expectation, and nothing else in it carries a quoted identifier.
	let Expected: BBTreeSet<String> = Committed
		.split('"')
		.skip(1)
		.step_by(2)
		.map(|Each| Each.to_string())
		.filter(|Each| !Each.is_empty() && *Each != "[]")
		.collect();

	let Missing: Vec<String> =
		Expected.difference(&Found.Names).cloned().collect();

	let Extra: Vec<String> =
		Found.Names.difference(&Expected).cloned().collect();

	assert!(
		Missing.is_empty() && Extra.is_empty(),
		"missing {:?}; extra {:?}; unresolved {} descriptor(s)",
		Missing,
		Extra,
		Found.Unresolved
	);

	// Set equality alone would accept a pass that resolved nothing and found
	// every name some other way. The unresolved count is the coverage claim,
	// so it is asserted separately rather than only appearing in a failure.
	assert_eq!(
		Found.Unresolved, 0,
		"every descriptor was resolved, not merely outnumbered"
	);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use LibraryRest::Prerequisite::ExtensionPoint;

use crate::Support::Upstream::Fn as Upstream;
