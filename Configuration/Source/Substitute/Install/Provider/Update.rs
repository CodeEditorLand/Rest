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

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
use crate::Substitute::Install::Contract::Report::Struct as Report;
use crate::Substitute::Install::Write::Put::Fn as Put;
use crate::Substitute::Install::Write::Record::Fn as Record;
use crate::Substitute::Install::Write::Replace::Fn as Replace;
use crate::Substitute::Install::Provider::Update_Text::Fn as Update_Text;
