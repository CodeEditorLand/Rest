//! # Policy::Schema::Research::ReachTopic::Containers: wrap the ReachTopic policy rows as Container rows

// Wrap every reach topic as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Reach::Explore::Classify::Topics::Const
		.iter(), |Row: &(&str, &str)| format!("ReachTopic@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
