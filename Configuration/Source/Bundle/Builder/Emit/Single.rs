//! # Bundle::Builder::Emit::Single: build each entry on its own
//!
//! ## Contract
//!
//! - `Single(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow>`: compiles each
//!   existing entry to its own output file, records the first source map path
//!   and returns the bundled file list and digest.
//! - `MUST` list only files actually written in the returned outcome.
//!
//! ## Limits
//!
//! - Missing entries are skipped silently.

impl BundleBuilder {

	/// Build each entry on its own.
	pub(in crate::Bundle::Builder) fn Single(
		&mut self,
	) -> anyhow::Result<Outcome::BundleOutcomeRow> {
		let mut Bundled = Vec::new();

		let mut Map: Option<String> = None;

		for Each in &self.Config.Entries {
			let Source = Path::new(Each);

			match Source.exists() {
				true => {},

				false => {
					continue;
				},
			}

			let Destination = self.Destination(Source);

			let Emitted = self.Compile(Source)?;

			Compiler::Output::Write::Fn(
				&Destination,

				&Emitted.Code,

				&Emitted.Map,
			)?;

			match &Emitted.Map {
				Some(_) => {
					match &Map {
						Some(_) => {},

						None => {
							Map =
								Some(format!("{}.map", Destination.display()));
						},
					}
				},

				None => {},
			}

			self.Processed.push(R!(Destination |> Lossy));

			Bundled.push(R!(Destination |> Lossy));
		}

		Ok(Outcome::BundleOutcomeRow {
			BundledFiles: Bundled,

			Hash: self.Digest(),

			OutputPath: self.Config.OutputDir.clone(),

			SourceMapPath: Map,
		})
	}
}

use std::path::Path;

use crate::{Bundle::Outcome, Compiler};

use super::super::BundleBuilder;
