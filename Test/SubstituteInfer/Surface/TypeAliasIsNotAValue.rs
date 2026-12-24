use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// A type alias lands in `Types` and not in `Names`.
#[test]
pub fn Fn() {
	let Each = Surface("export type T = string;\n");

	assert!(Each.Names.is_empty());

	assert_eq!(Each.Types, Set(&["T"]));
}
