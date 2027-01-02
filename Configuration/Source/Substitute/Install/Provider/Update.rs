//! # Substitute::Install::Provider::Update: install the update provider over both workbench update modules on the Land host (the Tauri-rendered workbench) only

/// Install the update provider over both workbench update modules on the Land
/// host (the Tauri-rendered workbench) only.
///
/// The Node server, the server-served `Remote` and `Headless` routes and the
/// Browser/Node shells are `StockUpstream`: they keep the upstream
/// `BrowserUpdateService` registration and no Mountain update provider is
/// placed. The extension-host-only flavours are `NoWorkbench`. A
/// non-`LandHost` tree that still carries the Land update marker is refused
/// instead of served.
pub(crate) fn With_Owner(
	Root: &Path,

	Report: &mut Report,

	Owner: ServiceOwner,
) {
	let Desktop = Contract::Service::UpdateService::Fn();

	let Browser = Contract::Service::AbstractUpdateService::Fn();

	let Modules =
		[Desktop.OriginalModule.as_str(), Browser.OriginalModule.as_str()];

	if Owner != ServiceOwner::LandHost {
		for Module in Modules {
			let Path = Root.join(Module);

			let Ok(Text) = std::fs::read_to_string(&Path) else {
				continue;
			};

			if Text.contains(UpdateMarker) {
				Report.Refused.push(format!(
					"{}: the tree carries the Land update provider on a \
					 non-LandHost variant (the Node server and server-served \
					 routes keep the stock BrowserUpdateService); rebuild the \
					 tree Clean to restore the upstream module",
					Path.display()
				));
			}
		}

		return;
	}

	let Present: Vec<&str> = Modules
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

use crate::{
	Flavor::ServiceOwner::ServiceOwner,
	Substitute::{
		Contract,
		Install::{
			Contract::{
				Report::ContractReportRowType as Report,
				UpdateMarker::Const as UpdateMarker,
			},
			Provider::Update_Text::Fn as Update_Text,
			Write::{
				Put::Fn as Put,
				Record::Fn as Record,
				Replace::Fn as Replace,
			},
		},
		Materialize,
		Type,
	},
};
