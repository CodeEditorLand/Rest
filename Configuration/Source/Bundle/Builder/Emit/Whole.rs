//! # Bundle::Builder::Emit::Whole: concatenate every entry
//!
//! ## Contract
//!
//! - `Whole(&mut self) -> anyhow::Result<Outcome::BundleOutcomeRow>`: compiles every
//!   existing entry, optionally shakes it, concatenates the emitted text under
//!   the configured output file name, combines the per-entry source maps into
//!   one `<output>.map` when any entry produced a map, appends one
//!   `sourceMappingURL` comment for it, and returns the bundled file list.
//! - `MUST` remove each entry's own map comment before concatenation and emit a
//!   single comment for the concatenated map (mechanism: `Strip::SourceMap` and
//!   the single append after the loop).
//! - `MUST` shift each chunk's generated line numbers by the lines before it
//!   and omit the segments of lines `Shake` dropped (mechanism:
//!   `Concatenate::Chunk::Lines`).
//! - `MUST` report `SourceMapPath` as `Some` only when the concatenated map was
//!   written.
//!
//! ## Limits
//!
//! - `Shake` is not a real tree shaker: it drops comment and empty lines, and a
//!   map segment on a dropped line is omitted rather than remapped to another
//!   line.
//! - The combined map keeps only the standard fields `version`, `file`,
//!   `sources`, optional `sourcesContent`, `names` and `mappings`; per-entry
//!   `sourceRoot` values are folded into the source names.
//! - Each chunk's map is the compiler's map before `Emit::Fn` appends its map
//!   comment and inlines runtime helpers; a chunk whose helper import expands
//!   to extra lines keeps the compiler's original generated line positions.

impl BundleBuilder {

	/// Concatenate every entry into one output file.
	pub(in crate::Bundle::Builder) fn Whole(
		&mut self,
	) -> anyhow::Result<Outcome::BundleOutcomeRow> {
		let mut Bundled = Vec::new();

		let mut All = String::new();

		let mut Chunks: Vec<Concatenate::Chunk> = Vec::new();

		let mut Line_Cursor = 0usize;

		let Paths: Vec<String> = self
			.Config
			.Entries
			.iter()
			.filter(|Each| Path::new(Each).exists())
			.cloned()
			.collect();

		for Each in Paths {
			let Source = Path::new(&Each);

			self.Collect(Source)?;

			let Emitted = self.Compile(Source)?;

			// The per-entry comment names that entry's own map; the
			// concatenated file gets one comment and one map below.
			let Code = match crate::Strip::SourceMap::Fn(&Emitted.Code, false) {
				Some(Stripped) => Stripped,

				None => Emitted.Code,
			};

			let Shaken = self.Config.TreeShaking;

			let Offset = Line_Cursor;

			let mut Lines: Vec<Option<usize>> = Vec::new();

			if Shaken {
				for Original in Code.split('\n') {
					let Trimmed = Original.trim();

					match Trimmed.is_empty() || Trimmed.starts_with("//") {
						true => {
							Lines.push(None);
						},

						false => {
							Lines.push(Some(Line_Cursor));

							Line_Cursor += 1;
						},
					}
				}

				All.push_str(&self.Shake(Code));
			} else {
				for Index in 0..Code.split('\n').count() {
					Lines.push(Some(Offset + Index));
				}

				Line_Cursor += Code.matches('\n').count() + 1;

				All.push_str(&Code);

				All.push('\n');
			}

			Chunks.push(Concatenate::Chunk {
				Map: Emitted.Map,

				Lines,

				Offset,

				Shaken,
			});

			self.Processed.push(Each.clone());

			Bundled.push(Each);
		}

		let Name = self.Name();

		let Destination = Path::new(&self.Config.OutputDir).join(&Name);

		let Map = Concatenate::Fn(&Chunks, &Name);

		let SourceMapPath = match &Map {
			Some(JSON) => {
				let _ = write!(All, "//# sourceMappingURL={Name}.map\n");

				let Map_Path = format!("{}.map", Destination.display());

				Write!(&Map_Path, JSON);

				Some(Map_Path)
			},

			None => None,
		};

		Write!(&Destination, &All);

		Ok(Outcome::BundleOutcomeRow {
			BundledFiles: Bundled,

			Hash: self.Digest(),

			OutputPath: R!(Destination |> Lossy),

			SourceMapPath,
		})
	}
}

mod Concatenate;

#[cfg(test)]
mod Tests;

use std::{fmt::Write as _, path::Path};

use crate::Bundle::Outcome;

use super::super::BundleBuilder;
