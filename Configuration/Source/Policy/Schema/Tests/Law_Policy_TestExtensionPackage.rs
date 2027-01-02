//! # Policy::Schema::Tests::Law_Policy_TestExtensionPackage: law-based coverage for Test::Package::Extension

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::Package::Extension::Fn,
	crate::Policy::Schema::Test::Package::Kind::Struct
);
