//! # Fact::Scan::History::TimelineRow: one `kind|id` row of the timeline
//!
//! ## Contract
//!
//! - `ContractTimelineRow`: one `kind|id` key with its newest
//!   (`First_Rev`/`First_Date`) and oldest (`Last_Rev`/`Last_Date`) carrying
//!   revision and date.
//! - `MUST` keep `Kind` as the prefix before the first `|` of the key
//!   (mechanism: `Timeline::Fn`).
//!
//! ## Limits
//!
//! - "First" is the newest revision and "last" the oldest, by the producer's
//!   date sort.
//! - Does not record gaps: a key absent for a revision is invisible here.

/// One `kind|id` row of the timeline.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ContractTimelineRow {
	/// `channel`, `command`, `service`, ... (the prefix before `|`).
	pub Kind: String,

	/// The `kind|id` key.
	pub ID: String,

	/// The newest revision that carried the id.
	pub First_Rev: String,

	/// The date of `First_Rev`.
	pub First_Date: String,

	/// The oldest revision that carried the id.
	pub Last_Rev: String,

	/// The date of `Last_Rev`.
	pub Last_Date: String,
}
