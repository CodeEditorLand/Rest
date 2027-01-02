//! # Test::Replace::RulesAreDerivedFromTheLayouts: the four rules are one layout difference, not four facts

/// The four rules are one layout difference, not four facts.
#[test]
pub fn Fn() {
	let Root = Replace::Package::PackageRoot::PackagePackageRoot {
		Original: "vs/../../",

		Selected: "vs/../",
	};

	let Rules = Replace::Package::Rules::Fn(&Root);

	assert_eq!(Rules.len(), Replace::Package::Packages::Const.len());

	for Each in &Rules {
		assert!(Each.Find.contains(&Root.Original), "{:?}", Each);

		assert!(Each.With.contains(&Root.Selected), "{:?}", Each);
	}

	assert_eq!(
		Replace::Package::Rules::Fn(&Replace::Package::Witness::Fn()),
		Replace::Package::NodeModules::Fn()
	);
}

use LibraryRest::Replace;

use crate::Support::{Rule::Fn as Rule, Source::Const as Source};
