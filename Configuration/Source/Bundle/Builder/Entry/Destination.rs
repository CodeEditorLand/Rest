//! # Bundle::Builder::Entry::Destination: the output path of one entry
//!
//! ## Contract
//!
//! - `Destination(&self, &Path) -> PathBuf`: the entry's own file name under
//!   the output directory, with a TypeScript suffix mapped to `.js`.
//!
//! ## Limits
//!
//! - Replaces every `.ts` in the file name, not only the suffix.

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
			.unwrap_or("output.js")
			.replace(".ts", ".js");

		Path::new(&self.Config.OutputDir).join(Name)
	}
}

use std::path::Path;

use super::super::Struct;
