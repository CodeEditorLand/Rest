//! # Test::Exclude::Family::FourteenFamilies: the exclude-family registry is a non-empty set of unique, patterned families: every family has a non-empty identity and at least one

/// The exclude-family registry is a non-empty set of unique, patterned
/// families: every family has a non-empty identity and at least one pattern,
/// and no two families share an identity (one owner per family).
#[test]
pub fn Fn() {
	let Families = Exclude::Family::Fn();

	assert!(!Families.is_empty());

	let mut Names: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Families {
		assert!(!Each.Identity.is_empty());

		assert!(!Each.Patterns.is_empty(), "{}", Each.Identity);

		assert!(
			Names.insert(Each.Identity),
			"duplicate family {}",
			Each.Identity
		);
	}

	assert_eq!(Names.len(), Families.len());
}

use LibraryRest::Exclude;
