//! # Policy::Schema::Test::Package::Kind: one upstream test-only package and the modules that need it

/// One upstream test-only package and the modules that need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct Struct;
