/// A surface from a TypeScript module.
pub fn Fn(Text:&str) -> Substitute::Infer::Surface::Struct {

	Substitute::Infer::Fn(Text, "Module.ts").expect("the fixture parses")
}

use LibraryRest::Substitute;

use crate::Support::{Electron::Fn as Electron, Set::Fn as Set};
