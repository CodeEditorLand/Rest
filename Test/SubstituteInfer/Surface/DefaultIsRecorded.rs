/// An anonymous default export sets `Default`.
#[test]
pub fn Fn() {

	assert!(Surface("export default class {}\n").Default);
}

use LibraryRest::Substitute;

use crate::Support::{
	Electron::Fn as Electron,
	Set::Fn as Set,
	Surface::Fn as Surface,
};
