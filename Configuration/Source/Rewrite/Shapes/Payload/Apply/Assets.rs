//! # Rewrite::Shapes::Payload::Apply::Assets

/// Emit the standalone payload stylesheets into
/// `<Root>/vs/workbench/browser/media/` so `Server::Stylesheet` concatenates
/// them into the one `workbench.css` bundle.
pub fn Fn(Root:&Path, Skip:bool, SkipUI:bool) -> Report {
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

		if std::fs::read_to_string(&Target).ok().as_deref()
			== Some(Content.as_str())
		{
			Report.Unchanged += 1;

			continue;
		}

		if let Some(Parent) = Target.parent() {
			if let Err(Why) = std::fs::create_dir_all(Parent) {
				Hosted::BestEffort_Stderr!(
					"asset directory {}: {Why}\n",
					Parent.display()
				);
			}
		}

		if std::fs::write(&Target, Content.as_bytes()).is_ok() {
			Report.Written.push(Target);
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
		Contract::Report::Struct as Report,
		Live::{Asset_Text::Fn as Asset_Text, Live_Dir::Fn as Live_Dir},
		Table::Asset_Table::Const as Asset_Table,
	},
	Program::Contract::Effect::Enum as Effect,
};
