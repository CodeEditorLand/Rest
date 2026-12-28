//! # Rewrite::Pass::Icon::Files

/// The prepared asset file names overlaid on the compiled tree, in the order
/// Maintain publishes them: the generic product logo and the two theme-aware
/// titlebar icons.
pub(crate) const Names:&[&str] = &[
	"code-icon.svg",

	"titlebar-application-icon-dark.svg",

	"titlebar-application-icon-light.svg",
];

/// Overlay every prepared Land product icon on the compiled tree.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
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

	let mut Written:Vec<PathBuf> = Vec::new();

	let mut Unchanged = 0usize;

	for Name in Names {
		let Ok(Bytes) = std::fs::read(Prepared.join(Name)) else {
			continue;
		};

		let Target = Target_Dir.join(Name);

		if std::fs::read(&Target).ok().as_deref() == Some(Bytes.as_slice()) {
			Unchanged += 1;

			continue;
		}

		if std::fs::write(&Target, &Bytes).is_ok() {
			Written.push(Target);
		}
	}

	Report { Written, Unchanged }
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Icon::Report::Struct as Report;
