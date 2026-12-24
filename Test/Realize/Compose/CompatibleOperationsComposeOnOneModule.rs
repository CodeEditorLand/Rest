use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// CSS, package-path and source-map operations compose on one module.
#[test]
pub fn Fn() {
	match Helper_Fn(
		"vs/editor/common/composed.js",
		concat!(
			"import './composed.css';\n",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
			"//# sourceMappingURL=composed.js.map\n",
		),
	) {
		Realize::Outcome::Enum::Realized(Each) => {
			assert!(
				Each.contains("_LOAD_CSS_WORKER"),
				"the CSS import was realised"
			);

			assert!(
				Each.contains("'vs/../node_modules'"),
				"the package path was rewritten"
			);

			assert!(
				!Each.contains("sourceMappingURL"),
				"the dangling source map was removed"
			);
		},

		Other => {
			panic!("expected a composed realization, got {:?}", Other);
		},
	}
}
