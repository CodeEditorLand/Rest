//! # Test::SubstituteInfer::Surface::TypeAliasIsNotAValue: a type alias lands in `Types` and not in `Names`

/// A type alias lands in `Types` and not in `Names`.
#[test]
pub fn Fn() {
	let Each = Surface("export type T = string;\n");

	assert!(Each.Names.is_empty());

	assert_eq!(Each.Types, Set(&["T"]));
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
