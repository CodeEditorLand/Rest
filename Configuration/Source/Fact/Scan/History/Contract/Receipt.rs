//! # Fact::Scan::History::Receipt: one replayed revision's receipt
//!
//! ## Contract
//!
//! - `Struct`: `{ Rev, Date, Blob, Digest, Scanned, Skipped, Services,
//!   Channels, Commands, Schemas, IDs }`; `Digest` is the SHA-256 of the sorted
//!   `kind|id` list.
//! - `MUST` carry the blob digest and the id digest so two replays can be
//!   compared (mechanism: `ReplayText::Fn`).
//!
//! ## Limits
//!
//! - Counts rows only; the rows themselves are not part of the receipt.
//! - `IDs` is sorted and deduplicated by the producer.

/// One replayed revision's receipt.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// The commit hash.
	pub Rev:String,

	/// The author date (`%aI`).
	pub Date:String,

	/// The blob's SHA-256.
	pub Blob:String,

	/// The SHA-256 of the sorted `kind|id` list.
	pub Digest:String,

	/// Files scanned (1 when the blob parsed).
	pub Scanned:usize,

	/// Files skipped (1 when the blob did not parse).
	pub Skipped:usize,

	/// Service rows.
	pub Services:usize,

	/// Channel rows.
	pub Channels:usize,

	/// Command rows.
	pub Commands:usize,

	/// Schema rows.
	pub Schemas:usize,

	/// The sorted `kind|id` list.
	#[serde(rename = "Ids")]
	pub IDs:Vec<String>,
}
