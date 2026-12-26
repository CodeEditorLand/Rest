//! # CLI::Run::Build::Watch::Pipeline::Query::Compile: compile one pinned module
//!
//! ## Contract
//!
//! - `Compile(&self, <File>) -> Result<(), String>`: compiles one pinned Editor
//!   module into the Rest tree through `Compiler::Lifecycle::Run::One::Fn`,
//!   naming the file and cause on failure.
//!
//! ## Limits
//!
//! - It compiles one module; importers are served as compiled.

impl Runner {

	/// Compile one pinned Editor module into the Rest tree.
	pub(crate) fn Compile(&self, File:&Path) -> Result<(), String> {
		let Compiler = self.Compiler();

		let Src = self.Src().to_string_lossy().to_string();

		let Out = self.Out().to_string_lossy().to_string();

		crate::Compiler::Lifecycle::Run::One::Fn(
			&Compiler,

			&File.to_string_lossy().to_string(),

			&Src,

			&Out,
		)
		.map_err(|Each| format!("{}: {}", Each.File, Each.Cause))
	}
}

use std::path::Path;

use super::super::Runner;
