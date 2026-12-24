use LibraryRest::Substitute;

use crate::Support::Set::Fn as Set;
use crate::Support::Electron::Fn as Electron;

/// A surface from a TypeScript module.
pub fn Fn(Text:&str) -> Substitute::Infer::Surface::Struct {
	Substitute::Infer::Fn(Text, "Module.ts").expect("the fixture parses")
}
