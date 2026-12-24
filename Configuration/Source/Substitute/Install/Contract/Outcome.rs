//! # Substitute::Install::Contract::Outcome

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;


/// One write attempt.
pub(crate) enum Enum {
	/// The file now holds the target bytes.
	Written,

	/// The file already held the target bytes.
	Unchanged,

	/// The write failed.
	Refused(String),
}
