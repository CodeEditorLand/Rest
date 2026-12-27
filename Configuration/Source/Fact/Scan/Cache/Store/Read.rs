//! # Fact::Scan::Cache::Store::Read: decode one record or miss
//!
//! ## Contract
//!
//! - `Fn(<Config>, <Key>) -> Option<Record::Struct>`: reads `Path::Fn(Config,
//!   Key)` and decodes it; a missing, unreadable or undecodable record is
//!   `None`.
//! - `MUST` treat every external-data failure (missing file, I/O error,
//!   malformed JSON, foreign schema) as a miss, never as an error of the scan.
//!
//! ## Limits
//!
//! - Identity and payload validation belong to `Record::Into_Contribution` /
//!   `Record::Into_Symbols`, not here.

/// Read and decode one cache record, or return `None` on any failure.
pub fn Fn(
	Config:&super::super::Config::Struct,
	Key:&str,
) -> Option<super::super::Record::Struct> {
	let Path = super::Path::Fn(Config, Key);

	let Bytes = std::fs::read(&Path).ok()?;

	let Record:super::super::Record::Struct =
		serde_json::from_slice(&Bytes).ok()?;

	if Record.Schema != super::super::Schema {
		return None;
	}

	Some(Record)
}
