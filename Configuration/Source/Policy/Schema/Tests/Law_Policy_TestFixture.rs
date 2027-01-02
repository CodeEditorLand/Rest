//! # Policy::Schema::Tests::Law_Policy_TestFixture: law-based coverage for Test::Fixture

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Fixture::Containers::Fn,
	crate::Policy::Schema::Test::Fixture::Kind::Struct
);
