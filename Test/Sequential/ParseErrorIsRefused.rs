//! # Test::Sequential::ParseErrorIsRefused: a parse error is returned as `Err`

/// A parse error is returned as `Err`.
#[test]
pub fn Fn() {
	assert!(Sequential::Fn::Fn("import ", false).is_err());
}

use LibraryRest::Sequential;

use crate::Support::Barrel::Const as Barrel;
