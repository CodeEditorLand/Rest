//! # Test::Substitute::Materialize::Specifier::CrossTreeProviderClimbsOut: a provider in another tree yields a parent-relative specifier

/// A provider in another tree yields a parent-relative specifier.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn(
			"vs/platform/ipc/electron-browser/mainProcessService.js",
			"vs/workbench/services/ipc/TauriMainProcessService.js",
		),
		Some(
			"../../../workbench/services/ipc/TauriMainProcessService.js"
				.to_string()
		)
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
