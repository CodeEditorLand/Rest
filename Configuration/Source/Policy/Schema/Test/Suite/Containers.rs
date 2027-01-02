//! # Policy::Schema::Test::Suite::Containers: wrap the Suite policy rows as Container rows

#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Build::Extension::Catalog::Suites::Const
		.iter(), |Row| format!("TestSuite@{}", Row.ID), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
