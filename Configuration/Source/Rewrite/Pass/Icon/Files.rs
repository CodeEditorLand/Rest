//! # Rewrite::Pass::Icon::Files: the prepared asset file names overlaid on the compiled tree, read from the prepared directory Maintain publishes

/// The prepared asset file names overlaid on the compiled tree, read from the
/// prepared directory Maintain publishes (`Element/Rest/Target/Icon`) instead
/// of a hand-maintained list: every `.svg` file there, sorted for a
/// deterministic publication order (the generic product logo and the two
/// theme-aware titlebar icons).
fn Names(Prepared: &Path) -> Vec<String> {
	let Ok(Entries) = std::fs::read_dir(Prepared) else {
		return Vec::new();
	};

	let mut Names: Vec<String> = Entries
		.filter_map(|Each| Each.ok())
		.filter_map(|Each| {
			let Name = Each.file_name().to_string_lossy().into_owned();

			match Name.ends_with(".svg") {
				true => Some(Name),

				false => None,
			}
		})
		.collect();

	Names.sort();

	Names
}

/// The file name of the real stylesheet the `TitlebarIcon` payload links.
pub(crate) const Stylesheet_Name: &str = "titlebar-application-icon.css";

/// The theme-aware titlebar stylesheet emitted next to the icons.
pub(crate) const Stylesheet: &str =
	include_str!("../../Program/Icon/TitlebarIcon.css");

/// Overlay every prepared Land product icon on the compiled tree and emit the
/// theme-aware titlebar stylesheet.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	// `Root` is `<Target>/out` (`Target` is `.../Target/Microsoft/VSCode` or
	// its staging sibling); `../../../Icon` is Rest's own `Target/Icon`, the
	// same directory for the staging tree and the live tree.
	let Prepared = Root.join("../../../Icon");

	let Target_Dir = Root.join("vs/workbench/browser/media");

	if !Target_Dir.is_dir() {
		return Report::default();
	}

	let mut Written: Vec<PathBuf> = Vec::new();

	let mut Unchanged = 0usize;

	let mut Refused: Vec<String> = Vec::new();

	for Name in Names(&Prepared) {
		let Target = Target_Dir.join(Name.as_str());

		match Hosted::File::Writes::CopyChanged::Fn(
			&Prepared.join(Name.as_str()),
			&Target,
		) {
			Ok(true) => {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Target);

				Written.push(Target)
			},

			Ok(false) => Unchanged += 1,

			Err(Hosted::File::Writes::CopyChanged::Fault::Read { .. }) => {},

			Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { .. }) => {},

			Err(Hosted::File::Writes::CopyChanged::Fault::Write { Why, .. }) => {
				Refused.push(format!("{}: {Why}", Target.display()))
			},
		}
	}

	let Stylesheet_Target = Target_Dir.join(Stylesheet_Name);

	match Hosted::File::Writes::WriteChanged::Fn(&Stylesheet_Target, Stylesheet) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(&Stylesheet_Target);

			Written.push(Stylesheet_Target)
		},

		Ok(false) => Unchanged += 1,

		Err(Cause) => {
			Refused.push(format!("{}: {Cause}", Stylesheet_Target.display()))
		},
	}

	Report { Written, Unchanged, Refused }
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Icon::Report::IconReportRow as Report;
