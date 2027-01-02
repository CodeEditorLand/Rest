//! # Substitute::Install::Provider::Telemetry_Text: the compiled telemetry provider

/// The compiled telemetry provider.
pub(crate) fn Fn() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/TelemetryService.js"
	))
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
