//! # Policy::Schema::Test::Package::Containers: wrap the Package policy rows as Container rows

// Wrap every Node-lane test package as an `Container<Struct>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Stage::Runtime::Packages
		.iter(), |Row| format!("TestPackage@{}", Row.Name), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{Kind::Struct, Preset::Struct as Preset};
