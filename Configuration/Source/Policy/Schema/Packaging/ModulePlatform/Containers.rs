//! # Policy::Schema::Packaging::ModulePlatform::Containers: wrap the ModulePlatform policy rows as Container rows

// Wrap every prebuilt platform name as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Modules::Platforms::Const
		.iter(), |Platform: &&str| format!("ModulePlatform@{}", Platform), |Platform| *Platform);

use super::{Kind::Struct, Preset::Struct as Preset};
