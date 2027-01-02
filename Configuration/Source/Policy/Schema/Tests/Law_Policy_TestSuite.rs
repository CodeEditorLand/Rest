//! # Policy::Schema::Tests::Law_Policy_TestSuite: law-based coverage for Test::Suite

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Suite::Containers::Fn,
	crate::Policy::Schema::Test::Suite::Kind::Struct
);
