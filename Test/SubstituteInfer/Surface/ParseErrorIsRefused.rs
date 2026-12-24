use LibraryRest::Substitute;

use crate::Support::Surface::Fn as Surface;
use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// A module that does not parse returns `Err`.
#[test]
pub fn Fn() {
	assert!(Substitute::Infer::Fn("export {", "Module.ts").is_err());
}
