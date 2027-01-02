//! # Policy::Schema::Tests::Law_Policy_TestHarnessFile: law-based coverage for Test::HarnessFile

#[cfg(feature = "TestStage")]
crate::Define_Rest_Law_Test!(
	Fn,
	crate::Policy::Schema::Test::HarnessFile::Containers::Fn,
	crate::Policy::Schema::Test::HarnessFile::Kind::Struct
);
