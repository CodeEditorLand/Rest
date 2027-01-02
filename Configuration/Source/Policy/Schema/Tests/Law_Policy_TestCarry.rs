//! # Policy::Schema::Tests::Law_Policy_TestCarry: law-based coverage for Test::Carry

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Carry::Containers::Fn,
	crate::Policy::Schema::Test::Carry::Kind::Struct
);
