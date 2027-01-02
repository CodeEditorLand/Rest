//! # Test::Realize::Replace::PackagePathsAreRewritten: package paths are shortened and the marker prepended

/// Package paths are shortened and the marker prepended.
#[test]
pub fn Fn() {
	assert_eq!(
		Helper_Fn(
			"vs/base/common/network.js",
			"const nodeModulesPath = 'vs/../../node_modules';\n",
		),
		Realize::Outcome::RealizeOutcomeEnum::Realized(format!(
			"{}\nconst nodeModulesPath = 'vs/../node_modules';\n",
			LibraryRest::Replace::Package::NodeModulesMarker::Const
		))
	);
}

use LibraryRest::{Realize, Substitute};

use crate::Support::{Contracts::Fn as Contracts, Fn::Fn as Helper_Fn};
