//! # Bundle::Builder::Emit::Shake: drop comments and empty lines
//!
//! ## Contract
//!
//! - `Shake(&self, String) -> String`: drops comment and empty lines from a
//!   concatenated bundle.
//!
//! ## Limits
//!
//! - It is not a real tree shaker: only comment and empty lines are removed.

impl BundleBuilder {

	/// Drop comments and empty lines from a concatenated bundle.
	pub(in crate::Bundle::Builder) fn Shake(&self, Content: String) -> String {
		let mut Result = String::new();

		for Line in Content.lines() {
			let Trimmed = Line.trim();

			match Trimmed.is_empty() || Trimmed.starts_with("//") {
				true => {},

				false => {
					Result.push_str(Line);

					Result.push('\n');
				},
			}
		}

		Result
	}
}

use super::super::BundleBuilder;
