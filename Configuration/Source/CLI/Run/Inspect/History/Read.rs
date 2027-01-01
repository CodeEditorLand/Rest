//! # CLI::Run::Inspect::History::Read: read every JSONL receipt already written
//!
//! ## Contract
//!
//! - `Fn(&Path) -> anyhow::Result<Vec<Receipt::Struct>>`: reads every JSONL
//!   receipt already written to `Out`.
//! - Refuses an unreadable, unparsable or inconsistent receipt file as `Err`
//!   (mechanism: `anyhow` and `Receipt::Validate`).
//!
//! ## Limits
//!
//! - Blank lines are skipped; a malformed line, a foreign field, an `IDs` list
//!   that is not strictly sorted and deduplicated, or a `Digest` that does not
//!   match `IDs` fails the whole read.

/// Read every JSONL receipt already written to `Out`.
pub(super) fn Fn(
	Out:&FSPath,
) -> anyhow::Result<Vec<crate::Fact::Scan::History::Contract::Receipt::ContractReceipt>>
{

	let File = std::fs::File::open(Out).map_err(|Each| {
		anyhow::anyhow!("receipt read {}: {Each}", Out.display())
	})?;

	let mut Rows = Vec::new();

	for Line in std::io::BufReader::new(File).lines() {
		let Line = Line.map_err(|Each| {
			anyhow::anyhow!("receipt read {}: {Each}", Out.display())
		})?;

		let Line = Line.trim();

		if Line.is_empty() {
			continue;
		}

		let Receipt = serde_json::from_str::<
			crate::Fact::Scan::History::Contract::Receipt::ContractReceipt,

		>(Line)
		.map_err(|Each| anyhow::anyhow!("receipt parse: {Each}"))?;

		Receipt
			.Validate()
			.map_err(|Each| anyhow::anyhow!("receipt invalid: {Each}"))?;

		Rows.push(Receipt);
	}

	Ok(Rows)
}

use std::io::BufRead;

use std::path::Path as FSPath;
