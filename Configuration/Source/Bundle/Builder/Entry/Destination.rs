//! # Bundle::Builder::Entry::Destination: the output path of one entry
//!
//! ## Contract
//!
//! - `Destination(&self, &Path) -> PathBuf`: the entry's own file name under
//!   the output directory, with a TypeScript suffix (`.ts`, `.tsx`, `.mts` or
//!   `.cts`) mapped to `.js`.
//! - `MUST` map only the trailing suffix: a `.ts` earlier in the file name is
//!   part of the name and is kept (mechanism: `strip_suffix` on the file name).

impl Struct {
	/// The output path one entry is compiled for: its own name under the output
	/// directory, with a TypeScript suffix mapped to `.js`.
	pub(in crate::Bundle::Builder) fn Destination(
		&self,

		Source:&Path,
	) -> std::path::PathBuf {
		let Name = Source
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or("output.js");

		let Name = ["ts", "tsx", "mts", "cts"]
			.iter()
			.find_map(|Extension| {
				let Suffix = format!(".{Extension}");

				Name.strip_suffix(Suffix.as_str())
					.map(|Stem| format!("{Stem}.js"))
			})
			.unwrap_or_else(|| Name.to_string());

		Path::new(&self.Config.OutputDir).join(Name)
	}
}

use std::path::Path;

use super::super::Struct;
