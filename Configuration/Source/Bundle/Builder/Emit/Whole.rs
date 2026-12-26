//! # Bundle::Builder::Emit::Whole: concatenate every entry
//!
//! ## Contract
//!
//! - `Whole(&mut self) -> anyhow::Result<Outcome::Struct>`: compiles every
//!   existing entry, optionally shakes it, writes the concatenated source under
//!   the configured output file name and returns the bundled file list.
//! - `MUST` report no concatenated source map (`SourceMapPath` is `None`).
//!
//! ## Limits
//!
//! - A concatenated map is not produced; per-module maps come from `Single` and
//!   the Rolldown fallback.

impl Struct {

	/// Concatenate every entry into one output file.
	pub(in crate::Bundle::Builder) fn Whole(
		&mut self,
	) -> anyhow::Result<Outcome::Struct> {
		let mut Bundled = Vec::new();

		let mut All = String::new();

		let Paths:Vec<String> = self
			.Config
			.Entries
			.iter()
			.filter(|Each| Path::new(Each).exists())
			.cloned()
			.collect();

		for Each in Paths {
			let Source = Path::new(&Each);

			self.Collect(Source)?;

			All.push_str(&self.Compile(Source)?.Code);

			All.push('\n');

			self.Processed.push(Each.clone());

			Bundled.push(Each);
		}

		match self.Config.TreeShaking {
			true => {
				All = self.Shake(All);
			},

			false => {},
		}

		let Name = self.Name();

		let Destination = Path::new(&self.Config.OutputDir).join(&Name);

		Write!(&Destination, &All);

		// `Whole` concatenates compiled modules into one file; a concatenated
		// map (with every source offset by the preceding modules) is not
		// produced here, so none is claimed. Per-module maps are written by
		// `Single` (through `Compiler::Output::Write`) and by the Rolldown
		// fallback.
		Ok(Outcome::Struct {
			BundledFiles:Bundled,

			Hash:self.Digest(),

			OutputPath:R!(Destination |> Lossy),

			SourceMapPath:None,
		})
	}
}

use std::path::Path;

use crate::Bundle::Outcome;

use super::super::Struct;
