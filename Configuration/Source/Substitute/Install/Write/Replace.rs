//! # Substitute::Install::Write::Replace


/// Replace an existing module with `Text`, or leave it absent.
pub(crate) fn Fn(Report:&mut Report, Path:&Path, Text:&str) {
	match std::fs::metadata(Path) {
		Ok(_) => {
			Record(Report, Path, Put(Path, Text));
		},

		Err(Cause) => {
			if Cause.kind() == std::io::ErrorKind::NotFound {
				Report.Unchanged += 1;
			} else {
				Report.Refused.push(format!("{}: {Cause}", Path.display()));
			}
		},
	}
}

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
use crate::Substitute::Install::Contract::Report::Struct as Report;
use crate::Substitute::Install::Write::Put::Fn as Put;
use crate::Substitute::Install::Write::Record::Fn as Record;
