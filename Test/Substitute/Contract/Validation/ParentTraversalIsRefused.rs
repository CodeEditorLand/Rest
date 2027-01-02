//! # Test::Substitute::Contract::Validation::ParentTraversalIsRefused: a module identity traversing above the root is refused

/// A module identity traversing above the root is refused.
#[test]
pub fn Fn() {
	assert_eq!(
		Reason(&Contract("vs/../../outside.js", "vs/platform/Other.js")),
		"a module identity must not traverse above its root"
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
