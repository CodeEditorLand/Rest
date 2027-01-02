//! # Test::Sequential::BarrelBecomesALoader: a side-effect barrel becomes the marked loader with each import awaited and the `main` re-export

/// A side-effect barrel becomes the marked loader with each import awaited and
/// the `main` re-export.
#[test]
pub fn Fn() {
	let Text =
		match Sequential::Fn::Fn(Barrel, false).expect("the module parses") {
			Sequential::Outcome::SequentialOutcomeEnum::Rewritten(Each) => Each,

			Other => {
				panic!("expected a rewrite, got {:?}", Other);
			},
		};

	assert!(Text.starts_with(Sequential::Marker::Const));

	assert!(Text.contains("const _Imports = [\"./a.js\",\"./b.js\"];"));

	assert!(Text.contains("await import(_Imports[_i])"));

	assert!(Text.contains(
		"export { main } from \"./electron-browser/desktop.main.js\";"
	));

	assert!(Text.contains("modules sequentially"));
}

use LibraryRest::Sequential;

use crate::Support::Barrel::Const as Barrel;
