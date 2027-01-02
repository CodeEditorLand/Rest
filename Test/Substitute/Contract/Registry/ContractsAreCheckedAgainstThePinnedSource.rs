//! # Test::Substitute::Contract::Registry::ContractsAreCheckedAgainstThePinnedSource: the contracts are checked against the pinned source tree, not assumed

/// The contracts are checked against the pinned source tree, not assumed.
///
/// Both update contracts name the real workbench modules under
/// `vs/workbench/services/update/`; the older
/// `vs/platform/update/common/*.js` targets were absent from the pinned tree.
/// The test asserts that every contract's original module exists, so a stale
/// target cannot read as a resolved contract.
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	let Verdict =
		LibraryRest::Substitute::Contract::Registry::Witness::Fn(&Root);

	assert_eq!(
		Verdict.len(),
		LibraryRest::Substitute::Contract::Registry::Registry::Fn().len()
	);

	let Update: Vec<&(String, bool)> = Verdict
		.iter()
		.filter(|(Identity, _)| Identity.contains("UpdateService"))
		.collect();

	assert!(!Update.is_empty(), "the update contracts are still declared");

	for (Identity, Present) in Update {
		assert!(*Present, "{} must resolve against the pinned tree", Identity);
	}

	assert!(
		Verdict.iter().all(|(_, Present)| *Present),
		"every contract's original module must exist in the pinned tree"
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
