//! # Apply::Fold: apply only the store's fold rules to every JavaScript module

/// Apply only the store's fold rules to every JavaScript module under `Root`.
///
/// The `compile` and `land` verbs emit Land's own JavaScript; the store's
/// `Freeze` rules (`Define::Rules::Fn`) apply there the same way they do to
/// the server tree, without the server-only transforms `Configured` carries.
pub fn Fn(
	Root: &Path,

	Defines: &[crate::Define::Rule::DefineRuleRow],
) -> Report {
	let mut Report = Report::default();

	if Defines.is_empty() {
		return Report;
	}

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		let Text =
			R!(Take_Ok_Or(Hosted::Scan::File::Text(Path), Each, _, continue));

		let Module = R!(Path
			.strip_prefix(Root)
			.map(|Each| Spatial::Path::Slash::Fn(&Each.to_string_lossy()))
			|> Default);

		match crate::Define::Fn::Fn(&Text, &Module, Defines) {
			Ok(Some(Next)) => {
				match Hosted::File::Writes::WriteChanged::Fn(Path, &Next) {
					Ok(true) => {
						let _ = Hosted::Scan::Cache::Invalidate_Any(Path);

						Report.Written.push(Path.to_path_buf())
					},

					Ok(false) => Report.Unchanged += 1,

					Err(Cause) => {
						Report.Refused.push(Refusal { Module, Reason: Cause })
					},
				}
			},

			Ok(None) => Report.Unchanged += 1,

			Err(Errors) => {
				Report.Refused.push(Refusal {
					Module,

					Reason: Errors.join("; "),
				})
			},
		}
	}

	Report
}

use std::path::Path;

use super::{
	Refusal::ApplyRefusal as Refusal,
	Report::ApplyReportRow as Report,
};
