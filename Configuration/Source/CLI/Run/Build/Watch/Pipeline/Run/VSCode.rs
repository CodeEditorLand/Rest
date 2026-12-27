//! # CLI::Run::Build::Watch::Pipeline::Run::VSCode: compile one pinned module and realise it
//!
//! ## Contract
//!
//! - `VSCode(&self, <File>) -> Result<(), String>`: compiles the one file into
//!   the Rest tree, realises the module and re-runs the tree rewrites so a
//!   recompiled module gets its patch back.
//!
//! ## Limits
//!
//! - A file outside the pinned source root is compiled but not realised.

impl Runner {
	/// Compile one pinned Editor module and realise it.
	pub(crate) fn VSCode(&self, File:&Path) -> Result<(), String> {
		self.Compile(File)?;

		let Src = self.Src();

		let Ok(Relative) = File.strip_prefix(&Src) else {
			return Ok(());
		};

		self.Realize_File(
			&Hosted::Path::Slash::Fn(
				&Relative.with_extension("js").to_string_lossy(),
			),
		)?;

		// The one-module rewrites (`Builtin`, `Search`, `Telemetry`) are
		// marker-guarded file passes; re-run them so a recompiled module gets
		// its patch back.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}
}

use std::path::Path;

use super::super::Runner;
