//! # Policy::Schema::Test::Carry::Containers: wrap the Carry policy rows as Container rows

// Wrap every verbatim extension fixture as an `Container<Struct>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Build::Extension::Catalog::Carries::Const
		.iter(), |Row| format!("TestCarry@{}", Row.Source), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
