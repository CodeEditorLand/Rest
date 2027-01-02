//! # Test::Substitute::Materialize::Specifier::ProviderOutsideRootIsRefused: a provider outside the module root yields `None`

/// A provider outside the module root yields `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn("vs/a.js", "other/b.js"),
		None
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
