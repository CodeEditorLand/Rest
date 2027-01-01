//! # Bundle::Builder::Emit::Name: the output file name
//!
//! ## Contract
//!
//! - `Name(&self) -> String`: the output file name, with `{name}` filled from
//!   the first entry.
//!
//! ## Limits
//!
//! - Falls back to `bundle` when the first entry has no file stem.

impl BundleBuilder {

	/// The output file name, with `{name}` filled from the first entry.
	pub(in crate::Bundle::Builder) fn Name(&self) -> String {
		let Name = self
			.Config
			.Entries
			.first()
			.and_then(|Each| Path::new(Each).file_stem())
			.and_then(|Each| Each.to_str())
			.unwrap_or("bundle");

		self.Config.OutputFile.replace("{name}", Name)
	}
}

use std::path::Path;

use super::super::BundleBuilder;
