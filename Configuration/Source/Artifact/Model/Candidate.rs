//! # Artifact::Model::Candidate: one source for one destination
//!
//! ## Contract
//!
//! - `ModelCandidateRow`: one source for one destination (`From`, `To`, `Recursive`,
//!   `Force`, `Exclude`).
//!
//! ## Limits
//!
//! - `Force` is carried from the contract; when false, a differing destination
//!   is left untouched and reported as `Conflict`.

/// One source for one destination.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ModelCandidateRow {

	/// A filesystem path, or a `data:text/javascript,` body.
	pub From: String,

	/// The destination path.
	pub To: String,

	/// Whether the source is a tree to copy rather than one file.
	pub Recursive: bool,

	/// Whether a differing destination may be overwritten.
	pub Force: bool,

	/// Substrings of a relative path that are never copied.
	///
	/// A recursive candidate copies a whole tree, and a tree usually carries
	/// more than the product needs: test suites, a bundled agent, perf
	/// fixtures. Excluding them here keeps the decision in the declaration
	/// instead of in a second copy command that does the same walk again.
	#[serde(default)]
	pub Exclude: Vec<String>,
}

use serde::Deserialize;
