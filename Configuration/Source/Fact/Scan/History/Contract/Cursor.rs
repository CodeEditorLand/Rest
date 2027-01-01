//! # Fact::Scan::History::Cursor: the resumable replay cursor record
//!
//! ## Contract
//!
//! - `ContractCursor`: the external `<Out>.cursor` JSON document `{ Blob, Date,
//!   Rev }` naming the last replayed revision's blob SHA-256, author date and
//!   commit hash; `Run::Fn` reads it to resume after `Rev` and rewrites it
//!   after every receipt line.
//! - `MUST` decode only the exact `Blob`/`Date`/`Rev` string fields
//!   (`#[serde(deny_unknown_fields)]`); a missing, extra or wrongly typed field
//!   is a malformed cursor that `Run::Fn` refuses.
//! - `Validate` `MUST` refuse an empty `Blob`, `Date` or `Rev` (mechanism:
//!   three empty checks).
//! - `MUST` serialize fields in `Blob`, `Date`, `Rev` order so the external
//!   document keeps its byte layout (mechanism: field declaration order).
//!
//! ## Limits
//!
//! - One record only: the cursor names the resume point, not a replay log.
//! - Does not check that `Rev` exists in git; `Run::Fn` refuses a cursor whose
//!   `Rev` is outside the file's history.

/// One replay cursor record.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractCursor {
	/// The blob's SHA-256 of the last replayed revision.
	pub Blob: String,

	/// The author date (`%aI`) of the last replayed revision.
	pub Date: String,

	/// The commit hash of the last replayed revision.
	pub Rev: String,
}

impl ContractCursor {
	/// Refuse an empty `Blob`, `Date` or `Rev`.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Blob.is_empty() {
			return Err("cursor has an empty Blob".to_string());
		}

		if self.Date.is_empty() {
			return Err("cursor has an empty Date".to_string());
		}

		if self.Rev.is_empty() {
			return Err("cursor has an empty Rev".to_string());
		}

		Ok(())
	}
}
