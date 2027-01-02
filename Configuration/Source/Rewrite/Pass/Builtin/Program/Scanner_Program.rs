//! # Rewrite::Pass::Builtin::Program::Scanner_Program: the compiled `Builtin/Scanner.ts` program: a class wrapper around the method so esbuild parses it; only the method text is spliced

/// The compiled `Builtin/Scanner.ts` program: a class wrapper around the
/// method so esbuild parses it; only the method text is spliced. Live when the
/// watch compiled it.
pub(crate) fn Fn() -> String {
	crate::Rewrite::Contract::Live_Compiled::Fn(
		"Builtin",
		"Scanner",
		crate::Rewrite::Macro::Compiled::Compiled!("Builtin", "Scanner"),
	)
}

use std::path::{Path, PathBuf};
