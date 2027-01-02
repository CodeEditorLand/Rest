//! # Policy::Schema::Test::Compile::Kind: one upstream extension test compile root

/// One upstream extension test compile root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg(feature = "TestStage")]
pub struct Struct;
