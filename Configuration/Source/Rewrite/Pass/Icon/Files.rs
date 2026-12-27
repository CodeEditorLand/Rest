//! # Rewrite::Pass::Icon::Files

/// Overlay the prepared Land product icon on the compiled tree.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	// `Root` is `<Target>/out` (`Target` is `.../Target/Microsoft/VSCode` or
	// its staging sibling); `../../../Icon` is Rest's own `Target/Icon`, the
	// same directory for the staging tree and the live tree.
	let Prepared = Root.join("../../../Icon/code-icon.svg");

	let Ok(Bytes) = std::fs::read(&Prepared) else {
		return Report::default();
	};

	let Target = Root.join("vs/workbench/browser/media/code-icon.svg");

	if std::fs::read(&Target).ok().as_deref() == Some(Bytes.as_slice()) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Some(Parent) = Target.parent() else {
		return Report::default();
	};

	if !Parent.is_dir() {
		return Report::default();
	}

	if std::fs::write(&Target, &Bytes).is_ok() {
		Report { Written:vec![Target], Unchanged:0 }
	} else {
		Report::default()
	}
}

use std::path::{Path, PathBuf};

use crate::Rewrite::Pass::Icon::Report::Struct as Report;
