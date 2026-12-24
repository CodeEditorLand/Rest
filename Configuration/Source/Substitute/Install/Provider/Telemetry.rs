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

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
use crate::Substitute::Install::Contract::TelemetryMarker::Const as TelemetryMarker;
use crate::Substitute::Install::Contract::Report::Struct as Report;
use crate::Substitute::Install::Write::Put::Fn as Put;
use crate::Substitute::Install::Write::Record::Fn as Record;
use crate::Substitute::Install::Write::Replace::Fn as Replace;
use crate::Substitute::Install::Write::ReExport::Fn as ReExport;
use crate::Substitute::Install::Provider::Telemetry_Text::Fn as Telemetry_Text;
