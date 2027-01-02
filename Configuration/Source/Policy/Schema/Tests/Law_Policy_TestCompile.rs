//! # Policy::Schema::Tests::Law_Policy_TestCompile: law-based coverage for Test::Compile

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Compile::Containers::Fn,
	crate::Policy::Schema::Test::Compile::Kind::Struct
);
