use LibraryRest::Realize;
use LibraryRest::Substitute;

use crate::Support::Contracts::Fn as Contracts;
use crate::Support::Fn::Fn as Helper_Fn;

/// Package paths are shortened and the marker prepended.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/base/common/network.js",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
		),
		Realize::Outcome::Enum::Realized(format!(
			"{}\nconst nodeModulesPath = 'vs/../node_modules';\n",
			LibraryRest::Replace::Package::NodeModulesMarker::Const
		))
	);
}
