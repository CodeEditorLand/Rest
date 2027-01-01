//! # Fact::Scan::History::Revision: one git revision of a file
//!
//! ## Contract
//!
//! - `ContractRevision`: one git revision: `Rev` (commit hash) and `Date`
//!   (author date `%aI`).
//! - `MUST` keep the commit hash and the author date as git printed them
//!   (mechanism: `Revisions::Fn`).
//!
//! ## Limits
//!
//! - Holds no author, subject or parent: only the hash and date.

/// One git revision of a file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ContractRevision {
	/// The commit hash.
	pub Rev: String,

	/// The author date (`%aI`).
	pub Date: String,
}
