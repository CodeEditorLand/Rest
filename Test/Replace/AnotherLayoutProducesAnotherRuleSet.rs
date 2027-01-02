//! # Test::Replace::AnotherLayoutProducesAnotherRuleSet: a different deployment layout produces different rules, without code edits

/// A different deployment layout produces different rules, without code edits.
#[test]
pub fn Fn() {
	let Rules = Replace::Package::Rules::Fn(
		&Replace::Package::PackageRoot::PackagePackageRoot {
			Original: "vs/../../",
			Selected: "vs/../../../",
		},
	);

	assert!(
		Rules.iter().all(|Each| Each.With.starts_with("'vs/../../../")),
		"{:?}",
		Rules
	);
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
