//! # Policy::Schema::Tests::Law_Policy_TestPackage: law-based coverage for Test::Package

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Package::Containers::Fn,
	crate::Policy::Schema::Test::Package::Kind::Struct
);
