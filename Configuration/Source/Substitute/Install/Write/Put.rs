//! # Substitute::Install::Write::Put

/// Write `Text` to `Path` only when the bytes differ, creating parents.
pub(crate) fn Fn(Path:&Path, Text:&str) -> Outcome {

	match std::fs::read_to_string(Path) {
		Ok(Current) => {
			if Current == Text {
				return Outcome::Unchanged;
			}
		},

		Err(Cause) => {
			if Cause.kind() != std::io::ErrorKind::NotFound {
				return Outcome::Refused(format!(
					"{}: {Cause}",

					Path.display()
				));
			}
		},
	}

	if let Some(Parent) = Path.parent() {
		if let Err(Cause) = std::fs::create_dir_all(Parent) {
			return Outcome::Refused(format!("{}: {Cause}", Path.display()));
		}
	}

	match std::fs::write(Path, Text) {
		Ok(_) => Outcome::Written,

		Err(Cause) => Outcome::Refused(format!("{}: {Cause}", Path.display())),
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::Contract::Outcome::Enum as Outcome,
	Materialize,
	Type,
};
