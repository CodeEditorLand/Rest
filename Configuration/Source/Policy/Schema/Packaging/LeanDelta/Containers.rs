//! # Policy::Schema::Packaging::LeanDelta::Containers: wrap the LeanDelta policy rows as Container rows

// Wrap every lean delta as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Server::Gate::Lean::Const
		.iter(), |Row: &(&str, &[&str])| format!("LeanDelta@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
