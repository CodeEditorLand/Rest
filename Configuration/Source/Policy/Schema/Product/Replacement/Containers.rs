//! # Policy::Schema::Product::Replacement::Containers: wrap the Replacement policy rows as Container rows

crate::Define_Rest_Projection_NonCopy!(pub Fn, Struct, Preset, crate::Rewrite::Shapes::Product::Replacements::Pairs()
		.into_iter(), |Row: &(&'static str, String)| format!("ProductReplacement@{}", Row.0), |Row| Row);

use super::{Kind::Struct, Preset::Struct as Preset};
