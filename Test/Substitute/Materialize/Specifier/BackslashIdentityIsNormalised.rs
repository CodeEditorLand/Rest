//! # Test::Substitute::Materialize::Specifier::BackslashIdentityIsNormalised: backslashes in the original module are normalised before computing the specifier

/// Backslashes in the original module are normalised before computing the
/// specifier.
#[test]
pub fn Fn() {
	assert_eq!(
		Substitute::Materialize::Specifier::Fn(
			"vs\\platform\\ipc\\mainProcessService.js",
			"vs/platform/ipc/Tauri.js",
		),
		Some("./Tauri.js".to_string())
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
