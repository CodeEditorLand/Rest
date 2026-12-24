use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// An anonymous default export sets `Default`.
#[test]
pub fn Fn() {
	assert!(Surface("export default class {}\n").Default);
}
