//! # Policy::Schema::Test::Compile::Containers: wrap the Compile policy rows as Container rows

#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Build::Extension::Catalog::Compiles::Const
		.iter(), |Row| format!("TestCompile@{}", Row.ID), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
