//! # Artifact::Model::Outcome: what one candidate set realised
//!
//! ## Contract
//!
//! - `ModelOutcomeEnum`: `Published`, `Unchanged`, `Missing`, `Conflict` or `Refused`, each
//!   carrying the candidate or the cause.
//!
//! ## Limits
//!
//! - Freshness by size and time is a fast path, not proof of content identity.

/// What one candidate set realised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelOutcomeEnum {

	/// The destination now holds the source bytes.
	Published(Candidate::ModelCandidateRow),

	/// The destination already held the source bytes.
	Unchanged(Candidate::ModelCandidateRow),

	/// No candidate source existed.
	Missing,

	/// The destination differs and the candidate may not overwrite it.
	Conflict(Candidate::ModelCandidateRow),

	/// The realisation failed.
	Refused(String),
}

use super::Candidate;
