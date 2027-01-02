//! # Substitute::Install::Provider::Telemetry: install the telemetry provider, copying the upstream module beside it first, and re-export the provider from the upstream module

/// Install the telemetry provider, copying the upstream module beside it
/// first, and re-export the provider from the upstream module.
pub(crate) fn Fn(Root: &Path, Report: &mut Report) {
	let TelemetryContract = Contract::Service::TelemetryService::Fn();

	let Original = Root.join(&TelemetryContract.OriginalModule);

	let Provider = Root.join(&TelemetryContract.ProviderModule);

	// The provider extends the upstream class as a sibling; the copy must sit
	// beside the provider, not beside the original when those differ.
	let Native = Provider
		.parent()
		.map(|Parent| Parent.join("CELNativeTelemetryService.js"))
		.unwrap_or_else(|| Root.join("CELNativeTelemetryService.js"));

	let Current = match std::fs::read_to_string(&Original) {
		Ok(Text) => Text,

		Err(Cause) => {
			if Cause.kind() == std::io::ErrorKind::NotFound {
				Report.Unchanged += 1;
			} else {
				Report.Refused.push(format!("{}: {Cause}", Original.display()));
			}

			return;
		},
	};

	Record(Report, &Provider, Put(&Provider, Telemetry_Text()));

	if Current.contains(TelemetryMarker) {
		if !Native.is_file() {
			Report.Refused.push(format!(
				"telemetry: {} is already substituted but the native copy {} \
				 is missing",
				Original.display(),
				Native.display()
			));

			return;
		}
	} else {
		Record(Report, &Native, Put(&Native, &Current));
	}

	match ReExport(&TelemetryContract, TelemetryMarker) {
		Ok(Text) => {
			Replace(Report, &Original, &Text);
		},

		Err(Reason) => {
			Report.Refused.push(format!("telemetry: {Reason}"));
		},
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::{
		Contract::{
			Report::ContractReportRowType as Report,
			TelemetryMarker::Const as TelemetryMarker,
		},
		Provider::Telemetry_Text::Fn as Telemetry_Text,
		Write::{
			Put::Fn as Put,
			ReExport::Fn as ReExport,
			Record::Fn as Record,
			Replace::Fn as Replace,
		},
	},
	Materialize,
	Type,
};
