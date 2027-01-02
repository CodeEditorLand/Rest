//! # Test::Define::Rewriting::AnImportedExportBecomesItsLiteralAndTheDeadBranchIsDropped: an imported export becomes its literal, its import is removed and the dead branch is dropped

/// An imported export becomes its literal, its import is removed and the dead
/// branch is dropped.
#[test]
pub fn Fn() {
	let Out = Define::Fn::Fn(
		"import { isMacintosh } from \"./platform.js\";\nif (isMacintosh) { \
		 Mac(); } else { Other(); }\n",
		"vs/base/common/window.js",
		&[Rule()],
	)
	.expect("the module parses")
	.expect("a rule owns the module");

	assert!(!Out.contains("platform.js"), "the import is removed: {Out}");

	assert!(!Out.contains("isMacintosh"), "the binding is gone: {Out}");

	assert!(Out.contains("Mac();"), "the taken branch stays: {Out}");

	assert!(!Out.contains("Other();"), "the dead branch is dropped: {Out}");
}

use LibraryRest::Define;

use crate::Support::{GlobalRule::Fn as GlobalRule, Rule::Fn as Rule};
