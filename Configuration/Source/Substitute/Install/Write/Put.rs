//! # Substitute::Install::Write::Put: write `Text` to `Path` only when the bytes differ, creating parents

/// Write `Text` to `Path` only when the bytes differ, creating parents.
pub(crate) fn Fn(Path: &Path, Text: &str) -> Outcome {
	match Hosted::File::Writes::WriteChanged::Fn(Path, Text) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(Path);

			Outcome::Written
		},

		Ok(false) => Outcome::Unchanged,

		Err(Cause) => Outcome::Refused(format!("{}: {Cause}", Path.display())),
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::Contract::Outcome::ContractOutcomeEnumType as Outcome,
	Materialize,
	Type,
};
