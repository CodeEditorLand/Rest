//! # Substitute::Install::Contract::Report

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;


/// What one install run wrote.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Modules whose bytes were changed.
	pub Written:Vec<PathBuf>,

	/// Modules that already held the target bytes, or were absent.
	pub Unchanged:usize,

	/// Modules that could not be written, with the reason.
	pub Refused:Vec<String>,
}
