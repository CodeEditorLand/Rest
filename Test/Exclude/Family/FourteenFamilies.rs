/// The registry has fourteen unique families and each carries a pattern.
#[test]
pub fn Fn() {

	let Families = Exclude::Family::Fn();

	assert_eq!(Families.len(), 14);

	for Each in &Families {
		assert!(!Each.Patterns.is_empty(), "{}", Each.Identity);
	}

	let Names:bbtree::unsync::BBTreeSet<&str> =
		Families.iter().map(|Each| Each.Identity).collect();

	assert_eq!(Names.len(), 14);
}

use LibraryRest::Exclude;
