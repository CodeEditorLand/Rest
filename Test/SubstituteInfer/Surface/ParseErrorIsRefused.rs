//! # Test::SubstituteInfer::Surface::ParseErrorIsRefused: a module that does not parse returns `Err`

/// A module that does not parse returns `Err`.
#[test]
pub fn Fn() {
	assert!(Substitute::Infer::Fn("export {", "Module.ts").is_err());
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
