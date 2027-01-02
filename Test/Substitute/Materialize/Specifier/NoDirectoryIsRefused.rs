//! # Test::Substitute::Materialize::Specifier::NoDirectoryIsRefused: an original module with no directory yields `None`

/// An original module with no directory yields `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn(
			"mainProcessService.js",
			"vs/platform/ipc/TauriMainProcessService.js",
		),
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
