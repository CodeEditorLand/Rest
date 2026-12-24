use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;

/// A reader that finds nothing.
pub fn Fn(_Specifier:&str) -> Option<String> { None }
