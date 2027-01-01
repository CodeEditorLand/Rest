//! # Fact::Scan::History::Change: one revision's additions and removals
//!
//! ## Contract
//!
//! - `ContractChangeRow`: one revision's `Added` and `Removed` ids relative to
//!   the previous (older) revision.
//! - `MUST` list only ids that differ between the two revisions (mechanism:
//!   `Changes::Fn`).
//!
//! ## Limits
//!
//! - Compares one revision with its immediate predecessor only.
//! - The first (oldest) revision lists every id as added.

/// One revision's additions and removals relative to the previous revision.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ContractChangeRow {
	/// The commit hash.
	pub Rev: String,

	/// The author date.
	pub Date: String,

	/// IDs present here and absent in the previous (older) revision.
	pub Added: Vec<String>,

	/// IDs present in the previous (older) revision and absent here.
	pub Removed: Vec<String>,
}
