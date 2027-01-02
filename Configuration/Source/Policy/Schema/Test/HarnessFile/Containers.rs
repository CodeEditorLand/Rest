//! # Policy::Schema::Test::HarnessFile::Containers: wrap the HarnessFile policy rows as Container rows

// Wrap every staged harness file as an `Container<Struct>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Stage::Harness::Files
		.iter(), |File| format!("TestHarnessFile@{File}"), |File| *File);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
