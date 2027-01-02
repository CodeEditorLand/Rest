//! # Test::SubstituteInfer::Support::Set: a set of export names

/// A set of export names.
pub fn Fn(Each: &[&str]) -> bbtree::unsync::BBTreeSet<String> {
	Each.iter().map(|Each| Each.to_string()).collect()
}

use LibraryRest::Substitute;

use crate::Support::{Electron::Fn as Electron, Surface::Fn as Surface};
