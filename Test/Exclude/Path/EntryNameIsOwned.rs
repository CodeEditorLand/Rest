//! # Test::Exclude::Path::EntryNameIsOwned: the `main.js` entry name is owned by the `Bootstrap` family

/// The `main.js` entry name is owned by the `Bootstrap` family.
#[test]
pub fn Fn() {
	assert!(
		Exclude::Path::Fn("out/main.js")
			.iter()
			.any(|Each| Each.Identity == "Bootstrap")
	);
}

use LibraryRest::Exclude;
