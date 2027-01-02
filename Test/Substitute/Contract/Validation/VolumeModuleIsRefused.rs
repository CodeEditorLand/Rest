//! # Test::Substitute::Contract::Validation::VolumeModuleIsRefused: a module identity naming a filesystem volume is refused

/// A module identity naming a filesystem volume is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract(
			"C:\\vs\\platform\\service.js",
			"vs/platform/Other.js"
		)),
		"a module identity must not name a filesystem volume"
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Contract::Fn as Contract,
	Electron::Fn as Electron,
	Reason::Fn as Reason,
	Shared::Fn as Shared,
	Write::Fn as Write,
};
