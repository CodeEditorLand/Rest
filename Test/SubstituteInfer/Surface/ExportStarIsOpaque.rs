/// `export *` marks the surface `Opaque`.
#[test]
pub fn Fn() {
	assert!(Surface("export * from \"./m.js\";\n").Opaque);
}

use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;
