//! # Test::SubstituteInfer::Surface::ReExportSpecifiersAreVisible: re-export specifiers appear under their exported names, including aliases

/// Re-export specifiers appear under their exported names, including aliases.
#[test]
pub fn Fn() {
	assert_eq!(
		Surface("export { X, Y as Z } from \"./m.js\";\n").Names,
		Set(&["X", "Z"])
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
