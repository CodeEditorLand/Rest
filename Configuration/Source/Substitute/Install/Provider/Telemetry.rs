//! # Substitute::Install::Provider::Telemetry

/// Install the telemetry provider and re-export it from the upstream module.
pub(crate) fn Fn(Root:&Path, Report:&mut Report) {

	let TelemetryContract = Contract::Service::TelemetryService::Fn();

	let Original = Root.join(&TelemetryContract.OriginalModule);

	if !Original.is_file() {
		Report.Unchanged += 1;

		return;
	}

	let Provider = Root.join(&TelemetryContract.ProviderModule);

	Record(Report, &Provider, Put(&Provider, Telemetry_Text()));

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
			Report::Struct as Report,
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
