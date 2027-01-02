//! # Test::Sequential::BoundImportIsNotASideEffect: a bound import is not rewritten; only the side-effect import is awaited

/// A bound import is not rewritten; only the side-effect import is awaited.
#[test]
pub fn Fn() {
	match Sequential::Fn::Fn(
		concat!("import { A } from './a.js';\n", "import './b.js';\n",),
		false,
	)
	.expect("the module parses")
	{
		Sequential::Outcome::SequentialOutcomeEnum::Rewritten(Each) => {
			assert!(Each.contains("const _Imports = [\"./b.js\"];"));

			assert!(Each.contains("await import(_Imports[_i])"));

			assert!(!Each.contains("\"./a.js\""));
		},

		Other => {
			panic!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::Sequential;

use crate::Support::Barrel::Const as Barrel;
