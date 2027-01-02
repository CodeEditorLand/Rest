//! # Policy::Schema::Packaging::ModulePrune::Containers: wrap the ModulePrune policy rows as Container rows

// Wrap every module prune pattern as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Modules::Prune::Const
		.iter(), |Row: &(&str, &str)| format!("ModulePrune@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
