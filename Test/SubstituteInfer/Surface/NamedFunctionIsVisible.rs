//! # Test::SubstituteInfer::Surface::NamedFunctionIsVisible: a named function export appears in `Names` and leaves `Types`, `Default` and `Opaque` empty

/// A named function export appears in `Names` and leaves `Types`, `Default`
/// and `Opaque` empty.
#[test]
pub fn Fn() {
	let Each = Surface("export function A() {}\n");

	assert_eq!(Each.Names, Set(&["A"]));

	assert!(Each.Types.is_empty());

	assert!(!Each.Default);

	assert!(!Each.Opaque);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
