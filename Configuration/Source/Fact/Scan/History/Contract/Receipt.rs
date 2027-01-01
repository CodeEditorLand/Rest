//! # Fact::Scan::History::Receipt: one replayed revision's receipt
//!
//! ## Contract
//!
//! - `ContractReceipt`: `{ Rev, Date, Blob, Digest, Scanned, Skipped, Services,
//!   Channels, Commands, Schemas, IDs }`; `Digest` is the SHA-256 of the sorted
//!   `kind|id` list.
//! - `MUST` carry the blob digest and the id digest so two replays can be
//!   compared (mechanism: `ReplayText::Fn`).
//! - `MUST` decode only the exact `Rev`, `Date`, `Blob`, `Digest`, `Scanned`,
//!   `Skipped`, `Services`, `Channels`, `Commands`, `Schemas` and `IDs` fields
//!   (`#[serde(deny_unknown_fields)]`), so a foreign receipt line fails the
//!   read.
//! - `Validate` `MUST` refuse an empty `Rev`/`Date`/`Blob`/`Digest`, an `IDs`
//!   list that is not strictly sorted and deduplicated, or a `Digest` that is
//!   not the SHA-256 of `IDs.join("\n")` (mechanism: `windows(2)` and
//!   `Projective::File::Digest_Of::Fn`).
//!
//! ## Limits
//!
//! - Counts rows only; the rows themselves are not part of the receipt.
//! - `IDs` is sorted and deduplicated by the producer.

/// One replayed revision's receipt.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractReceipt {
	/// The commit hash.
	pub Rev: String,

	/// The author date (`%aI`).
	pub Date: String,

	/// The blob's SHA-256.
	pub Blob: String,

	/// The SHA-256 of the sorted `kind|id` list.
	pub Digest: String,

	/// Files scanned (1 when the blob parsed).
	pub Scanned: usize,

	/// Files skipped (1 when the blob did not parse).
	pub Skipped: usize,

	/// Service rows.
	pub Services: usize,

	/// Channel rows.
	pub Channels: usize,

	/// Command rows.
	pub Commands: usize,

	/// Schema rows.
	pub Schemas: usize,

	/// The sorted `kind|id` list.
	#[serde(rename = "IDs")]
	pub IDs: Vec<String>,
}

impl ContractReceipt {
	/// Refuse an empty identity or digest, an `IDs` list that is not strictly
	/// sorted and deduplicated, or a `Digest` that does not match `IDs`.
	pub fn Validate(&self) -> Result<(), String> {
		for (Name, Value) in [
			("Rev", &self.Rev),
			("Date", &self.Date),
			("Blob", &self.Blob),
			("Digest", &self.Digest),
		] {
			if Value.is_empty() {
				return Err(format!("receipt has an empty {Name}"));
			}
		}

		if self.IDs.windows(2).any(|Pair| Pair[0] >= Pair[1]) {
			return Err("receipt IDs are not strictly sorted and deduplicated"
				.to_string());
		}

		let Computed = Projective::File::Digest_Of::Fn(&self.IDs.join("\n"));

		if Computed != self.Digest {
			return Err(format!(
				"receipt digest mismatch: stored {} computed {Computed}",
				self.Digest
			));
		}

		Ok(())
	}
}
