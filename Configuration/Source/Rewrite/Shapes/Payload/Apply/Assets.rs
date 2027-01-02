//! # Rewrite::Shapes::Payload::Apply::Assets: emit the standalone payload stylesheets into `<Root>/vs/workbench/browser/media/` so `Server::Stylesheet` concatenates them into the one `workbench.css` bundle

/// Emit the standalone payload stylesheets into
/// `<Root>/vs/workbench/browser/media/` so `Server::Stylesheet` concatenates
/// them into the one `workbench.css` bundle.
pub fn Fn(Root: &Path, Skip: bool, SkipUI: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let Live = Live_Dir();

	for Asset in Asset_Table.iter() {
		if SkipUI && Asset.UI {
			continue;
		}

		let Content = Asset_Text(Asset, Live.as_deref());

		debug_assert!(
			Content.contains(Asset.Marker),
			"{} stylesheet is missing its marker",
			Asset.Name
		);

		let Target = Root.join(Asset.File);

		match Hosted::File::Writes::WriteChanged::Fn(&Target, &Content) {
			Ok(true) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Target);

				Report.Written.push(Target)
			},

			Ok(false) => Report.Unchanged += 1,

			Err(Cause) => {
				Report.Refused.push(Refusal { Path: Target, Reason: Cause })
			},
		}
	}

	Report
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Contract::{
			Refusal::ContractRefusalRow as Refusal,
			Report::ContractReportRowType as Report,
		},
		Live::{Asset_Text::Fn as Asset_Text, Live_Dir::Fn as Live_Dir},
		Table::Asset_Table::Const as Asset_Table,
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
