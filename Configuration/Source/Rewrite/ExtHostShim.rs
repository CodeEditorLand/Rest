//! # Rewrite::ExtHostShim: skip the ext-host save participant under the Wind shim
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/api/browser/mainThreadSaveParticipant.js` under `Root` so
//!   `ExtHostSaveParticipant.participate` returns `undefined` immediately when
//!   the Wind extension-host shim is active
//!   (`globalThis.__LAND_EXTHOST_SHIM__`). The shim fakes the Ready/Initialized
//!   handshake and cannot answer `$participateInSave`, so every save otherwise
//!   waits the upstream 1750 ms timeout.
//! - `MUST` be marker-guarded (`/* LAND_EXTHOST_SHIM_SAVE */`) and idempotent:
//!   a module that already carries the marker is reported `Unchanged`, and a
//!   module that does not carry the compiled `participate` anchor is reported
//!   `Unchanged`.
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Only the save participant is skipped; other extension-host RPC calls keep
//!   their upstream timeouts until a real extension host is connected.

use std::path::{Path, PathBuf};

/// What the save-participant pass wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// The module whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// The module that already carried the marker (or lacked the original).
	pub Unchanged:usize,
}

/// The marker the rewritten method carries.
const Marker:&str = "/* LAND_EXTHOST_SHIM_SAVE */";

/// The compiled `participate` anchor: the upstream method text the rewrite
/// extends.
const Original:&str = "\tasync participate(editorModel, context, _progress, token) {\n\t\tif (!editorModel.textEditorModel || !shouldSynchronizeModel(editorModel.textEditorModel)) {";

/// The replacement method head: skips the participant under the Wind shim.
const Replacement:&str = "\tasync participate(editorModel, context, _progress, token) {\n\t\t/* LAND_EXTHOST_SHIM_SAVE */\n\t\t// The Wind extension-host shim fakes the Ready/Initialized handshake\n\t\t// and cannot answer RPC; waiting for $participateInSave only burns the\n\t\t// 1750 ms timeout on every save.\n\t\tif (globalThis.__LAND_EXTHOST_SHIM__) {\n\t\t\treturn undefined;\n\t\t}\n\t\tif (!editorModel.textEditorModel || !shouldSynchronizeModel(editorModel.textEditorModel)) {";

/// Rewrite the save-participant module under `Root` to skip the ext-host
/// participant when the Wind shim is active.
pub fn Files(Root:&Path, Skip:bool) -> Report {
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

	let Next = Text.replacen(Original, Replacement, 1);

	if std::fs::write(&Path, Next).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The pass rewrites once, then reports the module unchanged.
	#[test]
	fn save_participant_rewritten_once() {
		let Dir = std::env::temp_dir()
			.join(format!("rest-exthost-shim-rewrite-{}", std::process::id()));

		let Path =
			Dir.join("vs/workbench/api/browser/mainThreadSaveParticipant.js");

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Original).expect("write");

		let First = Files(&Dir, false);

		assert_eq!(First.Written.len(), 1, "first pass writes the module");

		let Text = std::fs::read_to_string(&Path).expect("read");

		assert!(Text.contains(Marker), "marker present");

		assert!(
			Text.contains("globalThis.__LAND_EXTHOST_SHIM__"),
			"shim guard present"
		);

		let Second = Files(&Dir, false);

		assert_eq!(Second.Written.len(), 0, "second pass is a no-op");

		assert_eq!(Second.Unchanged, 1);

		let _ = std::fs::remove_dir_all(&Dir);
	}
}
