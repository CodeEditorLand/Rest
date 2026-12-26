//! # Bundle::Builder::Entry::Collect: collect one entry's imports
//!
//! ## Contract
//!
//! - `Collect(&mut self, &Path) -> anyhow::Result<()>`: scans the entry's lines
//!   for `import ... from "..."` specifiers and stores them in the module graph
//!   under the entry's lossy path.
//!
//! ## Limits
//!
//! - Extracts import specifiers by scanning lines, not by parsing.

impl Struct {

	/// Collect the imports one entry names.
	pub(in crate::Bundle::Builder) fn Collect(
		&mut self,

		Source:&Path,
	) -> anyhow::Result<()> {
		let Text = Read!(Source);

		let mut Dependencies = Vec::new();

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			match Trimmed.starts_with("import ") {
				true => {
					match Trimmed.find("from") {
						Some(At) => {
							let Rest = &Trimmed[At + 4..];

							match Rest.find('"') {
								Some(Open) => {
									match Rest[Open + 1..].find('"') {
										Some(Close) => {
											Dependencies.push(
												Rest[Open + 1
													..Open + 1 + Close]
													.to_string(),
											);
										},

										None => {},
									}
								},

								None => {},
							}
						},

						None => {},
					}
				},

				false => {},
			}
		}

		self.ModuleGraph.insert(R!(Source |> Lossy), Dependencies);

		Ok(())
	}
}

use std::path::Path;

use super::super::Struct;
