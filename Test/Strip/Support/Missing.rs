//! # Test::Strip::Support::Missing: a reader that finds nothing

/// A reader that finds nothing.
pub fn Fn(_Specifier: &str) -> Option<String> { None }

use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
