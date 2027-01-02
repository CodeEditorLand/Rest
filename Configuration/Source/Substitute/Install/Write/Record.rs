//! # Substitute::Install::Write::Record: record one outcome in the report

/// Record one outcome in the report.
pub(crate) fn Fn(Report: &mut Report, Path: &Path, Outcome: Outcome) {
	match Outcome {
		Outcome::Written => Report.Written.push(Path.to_path_buf()),

		Outcome::Unchanged => Report.Unchanged += 1,

		Outcome::Refused(Reason) => Report.Refused.push(Reason),
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Report::ContractReportRowType as Report,
	},
	Materialize,
	Type,
};
