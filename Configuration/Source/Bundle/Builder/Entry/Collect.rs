//! # Bundle::Builder::Entry::Collect: collect one entry's imports
//!
//! ## Contract
//!
//! - `Collect(&mut self, &Path) -> anyhow::Result<()>`: parses the entry with
//!   the OXC parser and stores every module specifier the AST names in the
//!   module graph under the entry's lossy path.
//! - `MUST` record a static import, re-export, side-effect import, literal
//!   dynamic `import()` and literal `require()`/`importAMDNodeModule()` call
//!   (mechanism: `Imports::Fn` walks the AST).
//!
//! ## Limits
//!
//! - A computed specifier is not recorded; parse diagnostics are ignored and
//!   the statements the parser recovered are still walked.

impl BundleBuilder {

	/// Collect the imports one entry names.
	pub(in crate::Bundle::Builder) fn Collect(
		&mut self,

		Source: &Path,
	) -> anyhow::Result<()> {
		let Text = Read!(Source);

		let Dependencies = super::Imports::Fn(&Text, Source);

		self.ModuleGraph.insert(R!(Source |> Lossy), Dependencies);

		Ok(())
	}
}

use std::path::Path;

use super::super::BundleBuilder;
