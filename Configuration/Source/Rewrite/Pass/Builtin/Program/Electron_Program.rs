//! # Rewrite::Pass::Builtin::Program::Electron_Program: the compiled `Builtin/Electron.ts` program: the imports and wrapper

/// The compiled `Builtin/Electron.ts` program: the imports and wrapper. Reads
/// the live payload directory when a watch session set `RestPayloadDir`, else
/// the compile-time embedded copy.
pub(crate) fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Builtin",
		"Electron",
		crate::Rewrite::Macro::Compiled::Compiled!("Builtin", "Electron"),
	)
}

use std::path::{Path, PathBuf};
