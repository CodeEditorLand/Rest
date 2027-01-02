//! # Policy::Schema::Test::Package::Extension: wrap the extension-lane test package rows as Container rows

// Wrap every extension-lane test package as an `Container<Struct>`.
#[cfg(feature = "TestStage")]
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Test::Stage::Runtime::Extension_Packages
		.iter(), |Row| format!("TestExtensionPackage@{}", Row.Name), |Row| *Row);

#[cfg(feature = "TestStage")]
use super::{ExtensionPreset::Struct as Preset, Kind::Struct};
