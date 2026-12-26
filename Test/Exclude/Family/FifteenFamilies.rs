/// The registry has fifteen unique families and each carries a pattern.
#[test]
pub fn Fn() {

	let Families = Exclude::Family::Fn();

	assert_eq!(Families.len(), 15);

	for Each in &Families {
		assert!(!Each.Patterns.is_empty(), "{}", Each.Identity);
	}

	let Names:bbtree::unsync::BBTreeSet<&str> =
		Families.iter().map(|Each| Each.Identity).collect();

	assert_eq!(Names.len(), 15);
}

use LibraryRest::Exclude;
