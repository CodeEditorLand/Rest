//! # Substitute::Install::Provider::Update

/// Install the update provider over both workbench update modules.
pub(crate) fn Fn(Root:&Path, Report:&mut Report) {
	let Desktop = Contract::Service::UpdateService::Fn();

	let Browser = Contract::Service::AbstractUpdateService::Fn();

	let Modules =
		[Desktop.OriginalModule.as_str(), Browser.OriginalModule.as_str()];

	let Present:Vec<&str> = Modules
		.iter()
		.copied()
		.filter(|Each| Root.join(*Each).is_file())
		.collect();

	if Present.is_empty() {
		Report.Unchanged += 1;

		return;
	}

	let Provider = Root.join(&Desktop.ProviderModule);

	Record(Report, &Provider, Put(&Provider, Update_Text()));

	for Module in Present {
		Replace(Report, &Root.join(Module), Update_Text());
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::{
		Contract::Report::ContractReportRowType as Report,
		Provider::Update_Text::Fn as Update_Text,
		Write::{Put::Fn as Put, Record::Fn as Record, Replace::Fn as Replace},
	},
	Materialize,
	Type,
};
