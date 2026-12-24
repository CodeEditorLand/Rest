//! # CLI::Run::Build::Watch::Pipeline::Run::Vscode: compile one pinned module and realise it
//!
//! ## Contract
//!
//! - `Vscode(&self, <File>) -> Result<(), String>`: compiles the one file into
//!   the Rest tree, realises the module and re-runs the tree rewrites so a
//!   recompiled module gets its patch back.
//!
//! ## Limits
//!
//! - A file outside the pinned source root is compiled but not realised.

use std::path::Path;

use super::super::Runner;

impl Runner {
	/// Compile one pinned Editor module and realise it.
	pub(crate) fn Vscode(&self, File:&Path) -> Result<(), String> {
		self.Compile(File)?;

		let Src = self.Src();

		let Ok(Relative) = File.strip_prefix(&Src) else {
			return Ok(());
		};

		self.Realize_File(
			&Relative.with_extension("js").to_string_lossy().replace('\\', "/"),
		)?;

		// The one-module rewrites (`Builtin`, `Search`, `Telemetry`) are
		// marker-guarded file passes; re-run them so a recompiled module gets
		// its patch back.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}
}
