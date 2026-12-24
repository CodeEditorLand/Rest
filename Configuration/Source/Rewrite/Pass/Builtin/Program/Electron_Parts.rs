//! # Rewrite::Pass::Builtin::Program::Electron_Parts


/// The imports and wrapper of the compiled `Builtin/Electron` program, split
/// at its marker: the import lines inserted after the `URI` import anchor and
/// the wrapper appended at the module tail.
pub(crate) fn Fn() -> (String, String) {
	let Program = Electron_Program();

	match Program.find(ElectronMarker) {
		Some(At) => (Program[..At].to_string(), Program[At..].to_string()),

		None => (String::new(), Program),
	}
}

use std::path::Path;
use std::path::PathBuf;
use crate::Rewrite::Pass::Builtin::Constants::ElectronMarker::Const as ElectronMarker;
use crate::Rewrite::Pass::Builtin::Program::Electron_Program::Fn as Electron_Program;
