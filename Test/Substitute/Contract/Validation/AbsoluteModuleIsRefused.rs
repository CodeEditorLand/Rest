//! # Test::Substitute::Contract::Validation::AbsoluteModuleIsRefused: an absolute module identity is refused

/// An absolute module identity is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract("/vs/platform/service.js", "vs/platform/Other.js")),
		"a module identity must be relative to its root"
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
