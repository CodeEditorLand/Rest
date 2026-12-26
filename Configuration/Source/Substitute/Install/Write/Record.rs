//! # Substitute::Install::Write::Record

/// Record one outcome in the report.
pub(crate) fn Fn(Report:&mut Report, Path:&Path, Outcome:Outcome) {

	match Outcome {
		Outcome::Written => Report.Written.push(Path.to_path_buf()),

		Outcome::Unchanged => Report.Unchanged += 1,

		Outcome::Refused(Reason) => Report.Refused.push(Reason),
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::Contract::{Outcome::Enum as Outcome, Report::Struct as Report},
	Materialize,
	Type,
};
