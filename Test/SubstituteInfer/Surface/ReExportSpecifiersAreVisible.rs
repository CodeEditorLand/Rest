use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// Re-export specifiers appear under their exported names, including aliases.
#[test]
pub fn Fn() {
	assert_eq!(
		Surface("export { X, Y as Z } from \"./m.js\";\n").Names,
		Set(&["X", "Z"])
	);
}
