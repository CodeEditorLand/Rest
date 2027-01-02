//! # Policy::Schema::Test::Runner::Containers: wrap the Runner policy rows as Container rows

#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Build::Extension::Catalog::Runner::Const
		.iter(), |File| format!("TestRunner@{File}"), |File| *File);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
