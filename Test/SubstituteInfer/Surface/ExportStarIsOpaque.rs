//! # Test::SubstituteInfer::Surface::ExportStarIsOpaque: `export *` marks the surface `Opaque`

/// `export *` marks the surface `Opaque`.
#[test]
pub fn Fn() {
	assert!(Surface("export * from \"./m.js\";\n").Opaque);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
