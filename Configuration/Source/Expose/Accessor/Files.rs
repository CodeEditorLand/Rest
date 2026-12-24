//! # Expose::Accessor::Files: write the compiled CELExposeAccessor module

/// Write the compiled `CELExposeAccessor` module into the workbench tree under
/// `Root`, rewriting it when the compiled text changed.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join(Accessor_Path);

	let Text = crate::Rewrite::Shapes::Payload::Live::Accessor_Text::Fn();

	if let Ok(Existing) = std::fs::read_to_string(&Path) {
		if Existing.trim_end() == Text.trim_end() {
			return Report { Written:Vec::new(), Unchanged:1 };
		}
	}

	if let Some(Parent) = Path.parent() {
		if std::fs::create_dir_all(Parent).is_err() {
			return Report::default();
		}
	}

	match std::fs::write(&Path, &Text) {
		Ok(_) => Report { Written:vec![Path], Unchanged:0 },

		Err(_) => Report::default(),
	}
}

use std::path::Path;

use super::Path::Const as Accessor_Path;
use super::Report::Struct as Report;
