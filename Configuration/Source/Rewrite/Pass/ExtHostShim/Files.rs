//! # Rewrite::Pass::ExtHostShim::Files

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::ExtHostShim::Report::Struct as Report;
use crate::Rewrite::Pass::ExtHostShim::Marker::Const as Marker;
use crate::Rewrite::Pass::ExtHostShim::Original::Const as Original;
use crate::Rewrite::Pass::ExtHostShim::Replacement::Const as Replacement;


/// Rewrite the save-participant module under `Root` to skip the ext-host
/// participant when the Wind shim is active.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path =
		Root.join("vs/workbench/api/browser/mainThreadSaveParticipant.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	if !Text.contains(Original) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	if std::fs::write(&Path, Text.replacen(Original, Replacement, 1)).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}
