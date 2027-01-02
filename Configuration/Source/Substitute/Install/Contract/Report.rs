//! # Substitute::Install::Contract::Report: what one install run wrote

/// What one install run wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ContractReportRowType {
	/// Modules whose bytes were changed.
	pub Written: Vec<PathBuf>,

	/// Modules that already held the target bytes, or were absent.
	pub Unchanged: usize,

	/// Modules that could not be written, with the reason.
	pub Refused: Vec<String>,
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
