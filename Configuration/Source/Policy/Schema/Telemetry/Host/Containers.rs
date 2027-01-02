//! # Policy::Schema::Telemetry::Host::Containers: wrap the Host policy rows as Container rows

// Wrap every telemetry host rewrite as an `Container<Struct>`.
crate::Define_Rest_Projection!(pub Fn, Struct, Preset, crate::Rewrite::Pass::Telemetry::Hosts::Const
		.iter(), |Row: &(&str, &str)| format!("TelemetryHost@{}", Row.0), |Row| *Row);

use super::{Kind::Struct, Preset::Struct as Preset};
