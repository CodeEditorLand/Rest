//! # CLI::Run::Inspect::History::Read: read every JSONL receipt already written
//!
//! ## Contract
//!
//! - `Fn(&Path) -> anyhow::Result<Vec<Receipt::Struct>>`: reads every JSONL
//!   receipt already written to `Out`.
//! - Refuses an unreadable or unparsable receipt file as `Err` (mechanism:
//!   `anyhow`).
//!
//! ## Limits
//!
//! - Blank lines are skipped; a malformed line fails the whole read.

/// Read every JSONL receipt already written to `Out`.
pub(super) fn Fn(
	Out:&FSPath,
) -> anyhow::Result<Vec<crate::Fact::Scan::History::Contract::Receipt::Struct>>
{

	let Text = std::fs::read_to_string(Out).map_err(|Each| {
		anyhow::anyhow!("receipt read {}: {Each}", Out.display())
	})?;

	let mut Rows = Vec::new();

	for Line in Text.lines() {
		let Line = Line.trim();

		if Line.is_empty() {
			continue;
		}

		Rows.push(
			serde_json::from_str::<
				crate::Fact::Scan::History::Contract::Receipt::Struct,

			>(Line)
			.map_err(|Each| anyhow::anyhow!("receipt parse: {Each}"))?,
		);
	}

	Ok(Rows)
}

use std::path::Path as FSPath;
