//! # Policy::Schema::Exclude::Family::Containers: wrap the Family policy rows as Container rows

// Wrap every declared exclusion family as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Exclude::Family::Fn()
		.into_iter(), |Row: crate::Exclude::Exclusion::ExcludeExclusion| format!("ExcludeFamily@{}", Row.Identity), |Row| Row);

use super::{Kind::Struct, Preset::Struct as Preset};
