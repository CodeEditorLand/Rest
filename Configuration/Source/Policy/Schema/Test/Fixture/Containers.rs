//! # Policy::Schema::Test::Fixture::Containers: wrap the Fixture policy rows as Container rows

// Wrap every curated source fixture as an `Container<Struct>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Stage::Runtime::Fixtures
		.iter(), |Row| format!("TestFixture@{}", Row.Path), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
