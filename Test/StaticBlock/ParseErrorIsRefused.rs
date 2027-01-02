//! # Test::StaticBlock::ParseErrorIsRefused: a parse error is returned as `Err`

/// A parse error is returned as `Err`.
#[test]
pub fn Fn() {
	assert!(StaticBlock::Fn::Fn("class A { static {").is_err());
}

use LibraryRest::StaticBlock;
