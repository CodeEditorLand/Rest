use LibraryRest::StaticBlock;

/// A parse error is returned as `Err`.
#[test]
pub fn Fn() {
	assert!(StaticBlock::Fn::Fn("class A { static {").is_err());
}
