//! # Test::Substitute::Contract::Validation::SelfSubstitutionIsRefused: replacing a module with itself is refused

/// Replacing a module with itself is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract("vs/platform/service.js", "vs/platform/service.js")),
		"a substitution must replace one module with another"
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
