//! # Rewrite::Pass::Telemetry::Hosts


/// The endpoint host literals the rewrite replaces.
pub(crate) const Const:&[(&str, &str)] = &[
	(
		"https://mobile.events.data.microsoft.com/OneCollector/1.0",
		"https://telemetry.invalid/OneCollector/1.0",
	),
	(
		"https://mobile.events.data.microsoft.com/ping",
		"https://telemetry.invalid/ping",
	),
];

use std::path::Path;
use std::path::PathBuf;
