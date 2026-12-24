use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
use crate::Support::Missing::Fn as Missing;

/// A parse error is returned as `Err`.
#[test]
pub fn Fn() {
	assert!(Strip::CSS::Fn("import {", "Module.js").is_err());
}
