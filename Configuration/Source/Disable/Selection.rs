//! # Disable::Selection: one selected subject and the module that realises it

/// One selected subject and the module that currently realises it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisableSelectionRow {
	/// What the selection is about.
	pub Subject: Subject,

	/// Where the subject is realised today, as a path inside the module root.
	pub Module: String,
}

use super::Subject::DisableSubjectEnum as Subject;
