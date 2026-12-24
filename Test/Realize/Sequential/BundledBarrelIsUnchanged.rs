use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// A bundled barrel is `Unchanged`.
#[test]
pub fn Fn() {
	let Outcome = Realize::Fn::Fn(
		"vs/workbench/workbench.desktop.main.js",
		"import './a.js';\n",
		&Realize::Context::Struct {
			Bundled:true,

			Configure:&LibraryRest::Configure::Witness::Fn(),

			Contracts:&Contracts(),

			Defines:&[],

			Disable:&LibraryRest::Disable::Witness::Fn(),

			Drag:None,

			MapExists:false,

			Sequential:&LibraryRest::Sequential::Witness::Fn(),

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	);

	assert_eq!(Outcome, Realize::Outcome::Enum::Unchanged);
}
