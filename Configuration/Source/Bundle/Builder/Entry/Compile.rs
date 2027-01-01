//! # Bundle::Builder::Entry::Compile: compile one entry
//!
//! ## Contract
//!
//! - `Compile(&self, &Path) -> anyhow::Result<Compiler::Output::Emit::OutputEmit>`:
//!   compiles one entry through `Compiler` with the bundle's options.
//!
//! ## Limits
//!
//! - Reads the source with `Read!`; a read or compile failure returns the
//!   error.

impl BundleBuilder {

	/// Compile one entry through `Compiler`, with the bundle's options.
	pub(in crate::Bundle::Builder) fn Compile(
		&self,

		Source: &Path,
	) -> anyhow::Result<Compiler::Output::Emit::OutputEmit> {
		let Text = Read!(Source);

		let Config = self.Config.Compiler();

		let Parser = Configuration::Stage::Parse::StageParse::Fn(&Config);

		let Options =
			Configuration::Stage::Transform::StageTransform::Fn(&Config);

		let Generator =
			Configuration::Stage::Generate::StageGenerateRowType::Fn(&Config);

		let Destination = self.Destination(Source);

		let Generated = Compiler::Stage::Parse::Compile(
			&Text,

			&Source.to_string_lossy(),

			&Parser,

			&Options,

			&Destination,

			&Generator,
		)?;

		Ok(Compiler::Output::Emit::Fn::Fn(
			Generated.Code,

			Generated.Map,

			&Destination,
		))
	}
}

use std::path::Path;

use crate::{Compiler, Configuration};

use super::super::BundleBuilder;
