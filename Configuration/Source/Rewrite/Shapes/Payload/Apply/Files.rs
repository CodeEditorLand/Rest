//! # Rewrite::Shapes::Payload::Apply::Files: append the stylesheet payloads to every owned sheet, emit standalone payload stylesheets into the workbench media directory, and patch `pre/index.html`

/// Append the stylesheet payloads to every owned sheet under `Root`, emit the
/// standalone payload stylesheets into the workbench media directory, and
/// apply the webview shell patches to the owned `pre/index.html` file.
pub fn Fn(Root: &Path, Skip: bool, SkipUI: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let mut Paths: Vec<PathBuf> = Vec::new();

	Collect(Root, &mut Paths);

	Paths.sort();

	for Path in Paths {
		let Module = Spatial::Path::Slash::Fn(&Path.to_string_lossy());

		// The webview shell is HTML, which the module pass never walks: apply
		// the iframe shell patches here (wire-level, so `DisableUIFixes` does
		// not gate them).
		if Module
			.ends_with("vs/workbench/contrib/webview/browser/pre/index.html")
		{
			if let Ok(Text) = Hosted::Scan::File::Text(&Path) {
				let mut Next = Text.to_string();

				let Product_Changed =
					match crate::Rewrite::Shapes::Product::Apply::Fn(&Next) {
						Some(Each) => {
							Next = Each;

							true
						},

						None => false,
					};

				let mut Shell_Refused: Option<String> = None;

				let Shell = match crate::Rewrite::Shapes::Webview::Apply::Apply::Fn(&Module, &Next)

				{
					Some(crate::Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Rewritten(Each)) => {
						Next = Each;

						true
					},

					Some(crate::Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Satisfied) => false,

					Some(crate::Rewrite::Shapes::Webview::Contract::Effect::ContractEffectEnumType::Refused(Reason)) => {
						Shell_Refused = Some(Reason);

						false
					},

					None => false,
				};

				let Refused_Here = Shell_Refused.is_some();

				if let Some(Reason) = Shell_Refused {
					Report.Refused.push(Refusal { Path: Path.clone(), Reason });
				}

				if Product_Changed || Shell {
					match Hosted::File::Writes::WriteChanged::Fn(&Path, &Next) {
						Ok(true) => {
							let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

							Report.Written.push(Path)
						},

						Ok(false) => Report.Unchanged += 1,

						Err(Cause) => {
							Report.Refused.push(Refusal { Path, Reason: Cause })
						},
					}
				} else if !Refused_Here {
					Report.Unchanged += 1;
				}
			}

			continue;
		}

		if SkipUI {
			continue;
		}

		let Sheet = Sheet_Table.iter().find(|Sheet| (Sheet.Owns)(&Module));

		let Some(Sheet) = Sheet else {
			continue;
		};

		let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
			continue;
		};

		let Text: &str = Text.as_ref();

		let Live = Live_Dir();

		let Sheet_Content = Sheet_Text(Sheet, Live.as_deref());

		// The sheet carries its marker at its head inside a `/* ... */`
		// comment: a present marker means the previous sheet starts at that
		// comment and runs to the end of the file, so a changed live sheet
		// replaces that tail instead of being skipped.
		let Next = match Text.find(Sheet.Marker) {
			Some(At) => {
				let Start = match Text[..At].rfind("/*") {
					Some(Index) => Index,

					None => At,
				};

				format!("{}\n{}", Text[..Start].trim_end(), Sheet_Content)
			},

			None => format!("{}\n{}", Text.trim_end(), Sheet_Content),
		};

		if Next.as_str() == &*Text {
			Report.Unchanged += 1;

			continue;
		}

		match Hosted::File::Writes::WriteChanged::Fn(&Path, &Next) {
			Ok(true) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

				Report.Written.push(Path)
			},

			Ok(false) => Report.Unchanged += 1,

			Err(Cause) => Report.Refused.push(Refusal { Path, Reason: Cause }),
		}
	}

	let mut Assets =
		crate::Rewrite::Shapes::Payload::Apply::Assets::Fn(Root, Skip, SkipUI);

	Report.Written.append(&mut Assets.Written);

	Report.Unchanged += Assets.Unchanged;

	Report.Refused.append(&mut Assets.Refused);

	Report
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Apply::Collect::Fn as Collect,
		Contract::{
			Refusal::ContractRefusalRow as Refusal,
			Report::ContractReportRowType as Report,
			Sheet::ContractSheet as Sheet,
		},
		Live::{Live_Dir::Fn as Live_Dir, Sheet_Text::Fn as Sheet_Text},
		Table::Sheet_Table::Const as Sheet_Table,
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
