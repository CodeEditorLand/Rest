//! # Policy::Schema::Tests::Law_Policy_TestRunner: law-based coverage for Test::Runner

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Runner::Containers::Fn,
	crate::Policy::Schema::Test::Runner::Kind::Struct
);
