//! # Test::SubstituteInfer::Surface::ConstAndClassAreVisible: const and class exports appear in `Names`

/// Const and class exports appear in `Names`.
#[test]
pub fn Fn() {
	assert_eq!(
		Surface("export const B = 1;\nexport class C {}\n").Names,
		Set(&["B", "C"])
	);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
