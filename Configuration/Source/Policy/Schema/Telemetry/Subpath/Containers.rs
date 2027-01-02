//! # Policy::Schema::Telemetry::Subpath::Containers: wrap the Subpath policy rows as Container rows

// Wrap every telemetry subpath rewrite as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Rewrite::Pass::Telemetry::Subpaths::Const
		.iter(), |Row: &(&str, &str)| format!("TelemetrySubpath@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
