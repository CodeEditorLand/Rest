//! # Expose::Accessor::Files: write the compiled CELExposeAccessor module

/// Write the compiled `CELExposeAccessor` module into the workbench tree under
/// `Root`, rewriting it when the compiled text changed.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join(Accessor_Path);

	let Text = crate::Rewrite::Shapes::Payload::Live::Accessor_Text::Fn();

	match Hosted::File::Writes::WriteChanged::Fn(&Path, &Text) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			Report { Written: vec![Path], Unchanged: 0, Refused: Vec::new() }
		},

		Ok(false) => {
			Report { Written: Vec::new(), Unchanged: 1, Refused: Vec::new() }
		},

		Err(Cause) => {
			Report {
				Refused: vec![format!("{}: {Cause}", Path.display())],
				..Report::default()
			}
		},
	}
}

use std::path::Path;

use super::{
	Path::Const as Accessor_Path,
	Report::AccessorReportRow as Report,
};
