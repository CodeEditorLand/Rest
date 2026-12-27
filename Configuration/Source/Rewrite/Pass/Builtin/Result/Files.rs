//! # Rewrite::Pass::Builtin::Result::Files

/// Rewrite the builtin extensions scanners under `Root` to read the manifest.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let mut Report = Report::default();

	let Path = Root.join(
		"vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js",
	);

	if let Ok(Text) = std::fs::read_to_string(&Path) {
		if let (Some(Start), Some(Body)) = (Text.find(Signature), Replacement())
		{
			match Block_End(&Text, Start) {
				Some(End) => {
					let Next =
						format!("{}{}{}", &Text[..Start], Body, &Text[End..]);

					if Next == Text {
						Report.Unchanged += 1;
					} else if std::fs::write(&Path, Next).is_ok() {
						Report.Written.push(Path);
					} else {
						Report.Unchanged += 1;
					}
				},

				None => {
					println!(
						"warn\tbuiltin: {} has an unclosed scanBuiltinExtensions \
						 block; the manifest scanner was not rewritten",
						Path.display()
					);

					Report.Unchanged += 1;
				},
			}
		} else {
			println!(
				"warn\tbuiltin: {} does not carry the scanBuiltinExtensions \
				 signature; the manifest scanner was not rewritten",
				Path.display()
			);

			Report.Unchanged += 1;
		}
	}

	let Electron = Root.join(
		"vs/workbench/services/extensions/electron-browser/extensionsScannerService.js",
	);

	if let Ok(Text) = std::fs::read_to_string(&Electron) {
		let (ElectronImports, ElectronWrapper) = Electron_Parts();

		let MarkerAt = Text
			.find(ElectronMarker)
			.or_else(|| Text.find(ElectronMarker_Legacy));

		// The wrapper must run after the class binding is initialised; a
		// marker before the class declaration is a previously prepended
		// (TDZ-broken) patch that gets repaired below.
		let Placed =
			match (MarkerAt, Text.find("let ExtensionsScannerService = class"))
			{
				(Some(At), Some(Class)) => At > Class,

				_ => false,
			};

		if Placed {
			// The wrapper is the module tail: rewrite it when it changed so a
			// live tree picks up the current patch without a tree rebuild.
			let At = MarkerAt.unwrap_or(Text.len());

			let Next =
				format!("{}\n{}", Text[..At].trim_end(), ElectronWrapper);

			if Next == Text {
				Report.Unchanged += 1;
			} else if std::fs::write(&Electron, Next).is_ok() {
				Report.Written.push(Electron);
			} else {
				Report.Unchanged += 1;
			}
		} else if let (Some(Import), Some(_Export)) =
			(Text.find(ElectronImportAnchor), Text.find(ElectronExportAnchor))
		{
			let Base = match MarkerAt {
				Some(At) => {
					let Tail = &Text[At..];

					let End = Tail
						.find("};\n")
						.map(|Offset| At + Offset + 3)
						.unwrap_or(Text.len());

					let Without = format!("{}{}", &Text[..At], &Text[End..]);

					Without.replacen(ElectronImports.as_str(), "", 1)
				},

				None => Text,
			};

			let ImportEnd = Base
				.find(ElectronImportAnchor)
				.map(|At| At + ElectronImportAnchor.len())
				.unwrap_or(Import);

			if std::fs::write(
				&Electron,
				format!(
					"{}\n{}",
					format!(
						"{}{}{}",
						&Base[..ImportEnd],
						ElectronImports,
						&Base[ImportEnd..]
					)
					.trim_end(),
					ElectronWrapper
				),
			)
			.is_ok()
			{
				Report.Written.push(Electron);
			}
		} else {
			println!(
				"warn\tbuiltin: {} does not carry the Electron scanner import \
				 and export anchors; the manifest scanner was not rewritten",
				Electron.display()
			);

			Report.Unchanged += 1;
		}
	}

	Report
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Builtin::{
	Constants::{
		ElectronExportAnchor::Const as ElectronExportAnchor,
		ElectronImportAnchor::Const as ElectronImportAnchor,
		ElectronMarker::Const as ElectronMarker,
		ElectronMarker_Legacy::Const as ElectronMarker_Legacy,
		Signature::Const as Signature,
	},
	Program::{
		Block_End::Fn as Block_End,
		Electron_Parts::Fn as Electron_Parts,
		Replacement::Fn as Replacement,
	},
	Result::Report::Struct as Report,
};
