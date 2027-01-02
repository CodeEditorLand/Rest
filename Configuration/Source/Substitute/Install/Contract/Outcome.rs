//! # Substitute::Install::Contract::Outcome: one write attempt

/// One write attempt.
pub(crate) enum ContractOutcomeEnumType {
	/// The file now holds the target bytes.
	Written,

	/// The file already held the target bytes.
	Unchanged,

	/// The write failed.
	Refused(String),
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
